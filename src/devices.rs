//! Lista urządzeń i wirtualny mikrofon.
//!
//! Linux (PipeWire/PulseAudio): urządzenia z `pactl`, strumień otwierany na
//! ALSA-owym urządzeniu "pulse" z PULSE_SOURCE / PULSE_SINK. Wirtualny mikrofon
//! (null-sink + remap-source) tworzymy sami.
//!
//! Windows / macOS: urządzenia z cpal (WASAPI / CoreAudio). Wirtualny mikrofon
//! zapewnia VB-Audio Virtual Cable albo BlackHole.

use anyhow::{bail, Context, Result};
use cpal::traits::{DeviceTrait, HostTrait};
use std::process::Command;

pub const VSINK: &str = "glosmod_sink";
pub const VMIC: &str = "glosmod_mic";
pub const VB_CABLE_URL: &str = "https://vb-audio.com/Cable/";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Backend {
    Pulse,
    Cpal,
}

#[derive(Clone, Debug)]
pub struct Device {
    pub backend: Backend,
    pub id: String,
    pub label: String,
    pub is_virtual: bool,
}

impl Device {
    pub fn key(&self) -> String {
        match self.backend {
            Backend::Pulse => format!("pulse:{}", self.id),
            Backend::Cpal => format!("cpal:{}", self.id),
        }
    }
}

// ---------------------------------------------------------------------------
fn pactl(args: &[&str]) -> Result<String> {
    let out = Command::new("pactl").args(args).output().context("brak programu pactl")?;
    if !out.status.success() {
        bail!("pactl {}: {}", args.join(" "), String::from_utf8_lossy(&out.stderr).trim());
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

pub fn pulse_available() -> bool {
    if !cfg!(target_os = "linux") || pactl(&["info"]).is_err() {
        return false;
    }
    cpal::default_host()
        .output_devices()
        .map(|mut it| it.any(|d| d.name().map(|n| n == "pulse").unwrap_or(false)))
        .unwrap_or(false)
}

fn pulse_list(kind: &str) -> Result<Vec<(String, String)>> {
    let v: serde_json::Value = serde_json::from_str(&pactl(&["-f", "json", "list", kind])?)?;
    Ok(v.as_array()
        .map(|a| {
            a.iter()
                .filter_map(|d| {
                    Some((d["name"].as_str()?.to_owned(), d["description"].as_str()?.to_owned()))
                })
                .collect()
        })
        .unwrap_or_default())
}

/// (wejścia, wyjścia). Wirtualny mikrofon jest pierwszym wyjściem.
pub fn list_devices(use_pulse: bool) -> Result<(Vec<Device>, Vec<Device>)> {
    if use_pulse {
        let def_src = pactl(&["get-default-source"]).unwrap_or_default().trim().to_owned();
        let def_sink = pactl(&["get-default-sink"]).unwrap_or_default().trim().to_owned();
        let mk = |(id, label): (String, String)| Device {
            backend: Backend::Pulse,
            id,
            label,
            is_virtual: false,
        };
        let mut ins: Vec<Device> = pulse_list("sources")?
            .into_iter()
            .filter(|(n, _)| !n.ends_with(".monitor") && n != VMIC)
            .map(mk)
            .collect();
        let mut outs: Vec<Device> =
            pulse_list("sinks")?.into_iter().filter(|(n, _)| n != VSINK).map(mk).collect();
        ins.sort_by_key(|d| d.id != def_src);
        outs.sort_by_key(|d| d.id != def_sink);
        outs.insert(
            0,
            Device {
                backend: Backend::Pulse,
                id: VSINK.into(),
                label: "Wirtualny mikrofon Glosmod".into(),
                is_virtual: true,
            },
        );
        return Ok((ins, outs));
    }

    let host = cpal::default_host();
    let def_in = host.default_input_device().and_then(|d| d.name().ok());
    let def_out = host.default_output_device().and_then(|d| d.name().ok());
    let mut ins: Vec<Device> = host
        .input_devices()?
        .filter_map(|d| d.name().ok())
        .map(|n| Device { backend: Backend::Cpal, label: n.clone(), id: n, is_virtual: false })
        .collect();
    let mut outs: Vec<Device> = host
        .output_devices()?
        .filter_map(|d| d.name().ok())
        .map(|n| Device {
            backend: Backend::Cpal,
            is_virtual: n.contains("CABLE Input") || n.contains("BlackHole") || n.contains("VB-Audio"),
            label: n.clone(),
            id: n,
        })
        .collect();
    ins.sort_by_key(|d| Some(&d.id) != def_in.as_ref());
    outs.sort_by_key(|d| (!d.is_virtual, Some(&d.id) != def_out.as_ref()));
    Ok((ins, outs))
}

// ---------------------------------------------------------------------------
/// Tworzy "Glosmod-Mikrofon" w PipeWire/PulseAudio i odsłuch przez loopback.
#[derive(Default)]
pub struct LinuxVirtualMic {
    modules: Vec<String>,
    loopback: Option<String>,
}

fn existing(kind: &str) -> Vec<String> {
    pactl(&["list", "short", kind])
        .unwrap_or_default()
        .lines()
        .filter_map(|l| l.split('\t').nth(1).map(str::to_owned))
        .collect()
}

impl LinuxVirtualMic {
    pub fn ensure(&mut self) -> Result<()> {
        if !existing("sinks").iter().any(|n| n == VSINK) {
            let id = pactl(&[
                "load-module",
                "module-null-sink",
                &format!("sink_name={VSINK}"),
                "sink_properties=device.description=Glosmod-Wyjscie",
                "rate=48000",
                "channels=2",
            ])?;
            self.modules.push(id.trim().to_owned());
        }
        if !existing("sources").iter().any(|n| n == VMIC) {
            let id = pactl(&[
                "load-module",
                "module-remap-source",
                &format!("master={VSINK}.monitor"),
                &format!("source_name={VMIC}"),
                "source_properties=device.description=Glosmod-Mikrofon",
            ])?;
            self.modules.push(id.trim().to_owned());
        }
        Ok(())
    }

    /// Odsłuch na podanym wyjściu; None wyłącza.
    pub fn set_monitor(&mut self, sink: Option<&str>) -> Result<()> {
        if let Some(m) = self.loopback.take() {
            let _ = pactl(&["unload-module", &m]);
        }
        if let Some(sink) = sink {
            let id = pactl(&[
                "load-module",
                "module-loopback",
                &format!("source={VSINK}.monitor"),
                &format!("sink={sink}"),
                "latency_msec=20",
                "source_dont_move=true",
                "sink_dont_move=true",
            ])?;
            self.loopback = Some(id.trim().to_owned());
        }
        Ok(())
    }

    pub fn remove(&mut self) {
        let _ = self.set_monitor(None);
        for m in self.modules.drain(..).rev() {
            let _ = pactl(&["unload-module", &m]);
        }
    }
}

impl Drop for LinuxVirtualMic {
    fn drop(&mut self) {
        self.remove();
    }
}
