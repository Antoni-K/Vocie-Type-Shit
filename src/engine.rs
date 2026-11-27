//! Silnik audio: mikrofon -> efekty -> wyjście (wirtualny mikrofon).
//!
//! Wejście i wyjście to osobne strumienie cpal połączone buforem kołowym.
//! Efekty liczone są w wątku wejścia. Wyjście resampluje liniowo, jeśli
//! urządzenia mają różne częstotliwości, i pilnuje poziomu bufora,
//! żeby opóźnienie nie rosło przy rozjeżdżających się zegarach.

use crate::devices::{Backend, Device};
use crate::dsp::{soft_clip, VoiceProcessor, VoiceSettings};
use anyhow::{anyhow, Context, Result};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{BufferSize, FromSample, Sample, SampleFormat, SizedSample, StreamConfig};
use ringbuf::traits::{Consumer, Observer, Producer, Split};
use ringbuf::{HeapCons, HeapProd, HeapRb};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

const PREFERRED_RATE: u32 = 48000;
const BLOCK: u32 = 256;

/// Odtwarzany dźwięk z soundboardu.
pub struct Voice {
    pub name: Arc<str>,
    data: Arc<Vec<f32>>,
    pos: usize,
}

impl Voice {
    pub fn progress(&self) -> f32 {
        self.pos as f32 / self.data.len().max(1) as f32
    }
}

#[derive(Default)]
pub struct Shared {
    pub settings: Mutex<VoiceSettings>,
    pub bypass: AtomicBool,
    pub voices: Mutex<Vec<Voice>>,
    sound_volume: AtomicU32,     // f32
    pub fx_on_sounds: AtomicBool, // efekty głosu także na dźwiękach
    in_peak: AtomicU32,
    out_peak: AtomicU32,
    fill: AtomicU32, // próbki czekające w buforze wyjścia
    pub error: Mutex<Option<String>>,
}

impl Shared {
    pub fn in_peak(&self) -> f32 {
        f32::from_bits(self.in_peak.load(Ordering::Relaxed))
    }
    pub fn out_peak(&self) -> f32 {
        f32::from_bits(self.out_peak.load(Ordering::Relaxed))
    }
    pub fn sound_volume(&self) -> f32 {
        f32::from_bits(self.sound_volume.load(Ordering::Relaxed))
    }
    pub fn set_sound_volume(&self, v: f32) {
        self.sound_volume.store(v.to_bits(), Ordering::Relaxed);
    }

    /// Dodaje do bufora grające dźwięki. Wywoływane w wątku audio.
    fn mix_sounds(&self, buf: &mut [f32]) {
        let Ok(mut voices) = self.voices.try_lock() else { return };
        if voices.is_empty() {
            return;
        }
        let g = self.sound_volume();
        for v in voices.iter_mut() {
            let n = buf.len().min(v.data.len() - v.pos);
            for (o, s) in buf[..n].iter_mut().zip(&v.data[v.pos..v.pos + n]) {
                *o += s * g;
            }
            v.pos += n;
        }
        voices.retain(|v| v.pos < v.data.len());
    }

    fn decay_peak(a: &AtomicU32, block_peak: f32) {
        let old = f32::from_bits(a.load(Ordering::Relaxed));
        a.store((old * 0.9).max(block_peak).to_bits(), Ordering::Relaxed);
    }
}

pub struct Engine {
    pub shared: Arc<Shared>,
    streams: Vec<cpal::Stream>,
    pub in_rate: u32,
    pub out_rate: u32,
    buffer_ms: f32,
}

impl Engine {
    pub fn new() -> Self {
        let shared = Shared::default();
        shared.set_sound_volume(1.0);
        Self {
            shared: Arc::new(shared),
            streams: Vec::new(),
            in_rate: 0,
            out_rate: 0,
            buffer_ms: 0.0,
        }
    }

    pub fn running(&self) -> bool {
        !self.streams.is_empty()
    }

    pub fn latency_ms(&self) -> f32 {
        if self.in_rate == 0 {
            return 0.0;
        }
        let fill = self.shared.fill.load(Ordering::Relaxed) as f32 / self.in_rate as f32 * 1000.0;
        let pitch = if self.shared.settings.lock().map(|s| s.pitch.abs() > 0.01).unwrap_or(false) {
            22.5
        } else {
            0.0
        };
        fill + self.buffer_ms + pitch
    }

    /// Odtwarza dźwięk; ponowne kliknięcie grającego dźwięku go zatrzymuje.
    pub fn toggle_sound(&self, name: &str, data: Arc<Vec<f32>>) {
        let mut v = self.shared.voices.lock().unwrap();
        if let Some(i) = v.iter().position(|x| &*x.name == name) {
            v.remove(i);
        } else {
            v.push(Voice { name: name.into(), data, pos: 0 });
        }
    }

    pub fn stop_sounds(&self) {
        self.shared.voices.lock().unwrap().clear();
    }

    /// Postęp grającego dźwięku (0..1), jeśli gra.
    pub fn sound_progress(&self, name: &str) -> Option<f32> {
        let v = self.shared.voices.lock().unwrap();
        v.iter().find(|x| &*x.name == name).map(Voice::progress)
    }

    pub fn stop(&mut self) {
        self.streams.clear(); // drop zatrzymuje strumienie
        self.stop_sounds();
        self.shared.in_peak.store(0, Ordering::Relaxed);
        self.shared.out_peak.store(0, Ordering::Relaxed);
        *self.shared.error.lock().unwrap() = None;
    }

    /// `monitor` – odsłuch w aplikacji (Windows/macOS). Linux robi to przez PipeWire.
    pub fn start(&mut self, inp: &Device, out: &Device, monitor: Option<&Device>) -> Result<()> {
        self.stop();
        let host = cpal::default_host();
        let (in_dev, out_dev) = if inp.backend == Backend::Pulse {
            // wtyczka ALSA "pulse" czyta te zmienne przy otwieraniu strumienia
            std::env::set_var("PULSE_SOURCE", &inp.id);
            std::env::set_var("PULSE_SINK", &out.id);
            std::env::set_var("PULSE_PROP", "application.name=Glosmod");
            (find(&host, "pulse", true)?, find(&host, "pulse", false)?)
        } else {
            (find(&host, &inp.id, true)?, find(&host, &out.id, false)?)
        };
        let mon_dev = match monitor.filter(|m| m.backend == Backend::Cpal) {
            Some(m) => match find(&host, &m.id, false) {
                Ok(d) => Some(d),
                Err(e) => {
                    *self.shared.error.lock().unwrap() = Some(format!("odsłuch: {e}"));
                    None
                }
            },
            None => None,
        };

        let (in_cfg, in_fmt) = pick_config(&in_dev, true)?;
        let (out_cfg, out_fmt) = pick_config(&out_dev, false)?;
        let first = self.open(&in_dev, &out_dev, mon_dev.as_ref(), (&in_cfg, in_fmt), (&out_cfg, out_fmt));
        if first.is_ok() {
            return Ok(());
        }
        // część sterowników nie przyjmuje stałego rozmiaru bufora – spróbuj domyślnego
        let unfix = |c: &StreamConfig| StreamConfig { buffer_size: BufferSize::Default, ..c.clone() };
        self.open(&in_dev, &out_dev, mon_dev.as_ref(), (&unfix(&in_cfg), in_fmt), (&unfix(&out_cfg), out_fmt))
            .map_err(|e| e.context(format!("{:#}", first.unwrap_err())))
    }

    fn open(
        &mut self,
        in_dev: &cpal::Device,
        out_dev: &cpal::Device,
        mon_dev: Option<&cpal::Device>,
        (in_cfg, in_fmt): (&StreamConfig, SampleFormat),
        (out_cfg, out_fmt): (&StreamConfig, SampleFormat),
    ) -> Result<()> {
        self.streams.clear();
        self.in_rate = in_cfg.sample_rate.0;
        self.out_rate = out_cfg.sample_rate.0;
        let rb_len = (self.in_rate as usize / 2).max(4096); // 0.5 s zapasu
        let (prod, cons) = HeapRb::<f32>::new(rb_len).split();
        let mut streams = Vec::new();

        let mut mon_prod = None;
        if let Some(d) = mon_dev {
            let res = pick_config(d, false).and_then(|(cfg, fmt)| {
                let (p, c) = HeapRb::<f32>::new(rb_len).split();
                Ok((build_output_any(d, cfg, fmt, c, self.in_rate, self.shared.clone(), false)?, p))
            });
            match res {
                Ok((s, p)) => {
                    streams.push(s);
                    mon_prod = Some(p);
                }
                Err(e) => *self.shared.error.lock().unwrap() = Some(format!("odsłuch: {e:#}")),
            }
        }
        let out_stream =
            build_output_any(out_dev, out_cfg.clone(), out_fmt, cons, self.in_rate, self.shared.clone(), true)?;
        let in_stream = build_input_any(in_dev, in_cfg.clone(), in_fmt, prod, mon_prod, self.shared.clone())?;
        out_stream.play()?;
        for s in &streams {
            s.play()?;
        }
        in_stream.play()?;
        streams.push(out_stream);
        streams.push(in_stream);
        self.streams = streams;

        let buf = |c: &StreamConfig| match c.buffer_size {
            BufferSize::Fixed(n) => n as f32 / c.sample_rate.0 as f32 * 1000.0,
            BufferSize::Default => 10.0,
        };
        self.buffer_ms = buf(in_cfg) + buf(out_cfg);
        Ok(())
    }
}

fn find(host: &cpal::Host, name: &str, input: bool) -> Result<cpal::Device> {
    let mut it: Box<dyn Iterator<Item = cpal::Device>> =
        if input { Box::new(host.input_devices()?) } else { Box::new(host.output_devices()?) };
    it.find(|d| d.name().map(|n| n == name).unwrap_or(false))
        .ok_or_else(|| anyhow!("nie znaleziono urządzenia „{name}”"))
}

/// Najlepiej 48 kHz, f32, 1 kanał na wejściu / 2 na wyjściu, mały bufor.
fn pick_config(dev: &cpal::Device, input: bool) -> Result<(StreamConfig, SampleFormat)> {
    let ranges: Vec<cpal::SupportedStreamConfigRange> = if input {
        dev.supported_input_configs()?.collect()
    } else {
        dev.supported_output_configs()?.collect()
    };
    let want_ch: u16 = if input { 1 } else { 2 };
    let score = |r: &cpal::SupportedStreamConfigRange| {
        let rate_ok = r.min_sample_rate().0 <= PREFERRED_RATE && PREFERRED_RATE <= r.max_sample_rate().0;
        (
            !rate_ok,
            r.channels() < want_ch.min(2) || r.channels() > 2 && r.channels() != want_ch,
            r.channels().abs_diff(want_ch),
            r.sample_format() != SampleFormat::F32,
        )
    };
    let best = ranges
        .iter()
        .filter(|r| {
            matches!(
                r.sample_format(),
                SampleFormat::F32 | SampleFormat::I16 | SampleFormat::I32 | SampleFormat::U16
            )
        })
        .min_by_key(|r| score(r))
        .cloned();
    let (cfg, fmt) = match best {
        Some(r) => {
            let rate = PREFERRED_RATE.clamp(r.min_sample_rate().0, r.max_sample_rate().0);
            let sc = r.with_sample_rate(cpal::SampleRate(rate));
            let mut cfg: StreamConfig = sc.config();
            cfg.buffer_size = match sc.buffer_size() {
                cpal::SupportedBufferSize::Range { min, max } if *min <= BLOCK && BLOCK <= *max => {
                    BufferSize::Fixed(BLOCK)
                }
                _ => BufferSize::Default,
            };
            (cfg, sc.sample_format())
        }
        None => {
            let d = if input { dev.default_input_config()? } else { dev.default_output_config()? };
            (d.config(), d.sample_format())
        }
    };
    Ok((cfg, fmt))
}

fn err_cb(shared: Arc<Shared>) -> impl FnMut(cpal::StreamError) + Send + 'static {
    move |e| {
        if let Ok(mut g) = shared.error.lock() {
            *g = Some(e.to_string());
        }
    }
}

// ---------------------------------------------------------------------------
fn build_input_any(
    dev: &cpal::Device,
    cfg: StreamConfig,
    fmt: SampleFormat,
    prod: HeapProd<f32>,
    mon: Option<HeapProd<f32>>,
    shared: Arc<Shared>,
) -> Result<cpal::Stream> {
    match fmt {
        SampleFormat::F32 => build_input::<f32>(dev, cfg, prod, mon, shared),
        SampleFormat::I16 => build_input::<i16>(dev, cfg, prod, mon, shared),
        SampleFormat::I32 => build_input::<i32>(dev, cfg, prod, mon, shared),
        SampleFormat::U16 => build_input::<u16>(dev, cfg, prod, mon, shared),
        f => Err(anyhow!("nieobsługiwany format wejścia {f:?}")),
    }
}

fn build_input<T>(
    dev: &cpal::Device,
    cfg: StreamConfig,
    mut prod: HeapProd<f32>,
    mut mon: Option<HeapProd<f32>>,
    shared: Arc<Shared>,
) -> Result<cpal::Stream>
where
    T: SizedSample,
    f32: FromSample<T>,
{
    let ch = cfg.channels as usize;
    let mut proc = VoiceProcessor::new(cfg.sample_rate.0);
    let mut settings = VoiceSettings::default();
    let mut mono: Vec<f32> = Vec::with_capacity(16384);
    let s2 = shared.clone();
    let cb = move |data: &[T], _: &cpal::InputCallbackInfo| {
        mono.clear();
        let inv = 1.0 / ch as f32;
        mono.extend(data.chunks(ch).map(|f| f.iter().map(|&s| f32::from_sample(s)).sum::<f32>() * inv));
        Shared::decay_peak(&shared.in_peak, mono.iter().fold(0.0, |m, v| m.max(v.abs())));
        if let Ok(g) = shared.settings.try_lock() {
            settings = *g;
        }
        let bypass = shared.bypass.load(Ordering::Relaxed);
        let fx_on_sounds = shared.fx_on_sounds.load(Ordering::Relaxed);
        if fx_on_sounds {
            shared.mix_sounds(&mut mono);
        }
        // przetwarzamy po kawałkach, żeby bramka i efekty dostawały równe bloki
        for chunk in mono.chunks_mut(BLOCK as usize) {
            proc.process(chunk, &settings, bypass);
        }
        if !fx_on_sounds {
            shared.mix_sounds(&mut mono);
            for x in mono.iter_mut() {
                *x = soft_clip(*x);
            }
        }
        Shared::decay_peak(&shared.out_peak, mono.iter().fold(0.0, |m, v| m.max(v.abs())));
        prod.push_slice(&mono);
        if let Some(m) = mon.as_mut() {
            m.push_slice(&mono);
        }
    };
    dev.build_input_stream(&cfg, cb, err_cb(s2), None).context("otwieranie mikrofonu")
}

fn build_output_any(
    dev: &cpal::Device,
    cfg: StreamConfig,
    fmt: SampleFormat,
    cons: HeapCons<f32>,
    in_rate: u32,
    shared: Arc<Shared>,
    report_fill: bool,
) -> Result<cpal::Stream> {
    match fmt {
        SampleFormat::F32 => build_output::<f32>(dev, cfg, cons, in_rate, shared, report_fill),
        SampleFormat::I16 => build_output::<i16>(dev, cfg, cons, in_rate, shared, report_fill),
        SampleFormat::I32 => build_output::<i32>(dev, cfg, cons, in_rate, shared, report_fill),
        SampleFormat::U16 => build_output::<u16>(dev, cfg, cons, in_rate, shared, report_fill),
        f => Err(anyhow!("nieobsługiwany format wyjścia {f:?}")),
    }
}

fn build_output<T>(
    dev: &cpal::Device,
    cfg: StreamConfig,
    mut cons: HeapCons<f32>,
    in_rate: u32,
    shared: Arc<Shared>,
    report_fill: bool,
) -> Result<cpal::Stream>
where
    T: SizedSample + FromSample<f32>,
{
    let ch = cfg.channels as usize;
    let step = in_rate as f64 / cfg.sample_rate.0 as f64;
    let prefill = (in_rate as usize / 100).max(BLOCK as usize); // ~10 ms
    let max_fill = in_rate as usize * 6 / 100; // > 60 ms -> nadrabiamy
    let (mut pos, mut prev, mut cur, mut primed) = (0.0f64, 0.0f32, 0.0f32, false);
    let s2 = shared.clone();
    let cb = move |data: &mut [T], _: &cpal::OutputCallbackInfo| {
        let fill = cons.occupied_len();
        if report_fill {
            shared.fill.store(fill as u32, Ordering::Relaxed);
        }
        if fill > max_fill {
            cons.skip(fill - prefill);
        }
        if !primed && cons.occupied_len() >= prefill {
            primed = true;
        }
        for frame in data.chunks_mut(ch) {
            let v = if primed {
                pos += step;
                while pos >= 1.0 {
                    prev = cur;
                    match cons.try_pop() {
                        Some(x) => cur = x,
                        None => {
                            primed = false; // niedobór – poczekaj na nowe dane
                            cur *= 0.5;
                        }
                    }
                    pos -= 1.0;
                }
                prev + (cur - prev) * pos as f32
            } else {
                0.0
            };
            for s in frame.iter_mut() {
                *s = T::from_sample(v);
            }
        }
    };
    dev.build_output_stream(&cfg, cb, err_cb(s2), None).context("otwieranie wyjścia")
}
