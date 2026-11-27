//! Soundboard: pliki dźwiękowe z folderu, dekodowane do mono f32.

use anyhow::{anyhow, Context, Result};
use std::collections::HashMap;
use std::fs::File;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use symphonia::core::audio::SampleBuffer;
use symphonia::core::codecs::DecoderOptions;
use symphonia::core::errors::Error as SymError;
use symphonia::core::formats::FormatOptions;
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::probe::Hint;

pub const EXTENSIONS: [&str; 5] = ["mp3", "wav", "ogg", "flac", "oga"];
const MAX_SECONDS: usize = 600; // dłuższe pliki są ucinane do 10 min

#[derive(Clone, Debug)]
pub struct Sound {
    pub name: String,
    pub path: PathBuf,
}

/// Folder dźwięków: $GLOSMOD_SOUNDS_DIR, inaczej <Muzyka>/Glosmod
/// (albo ~/.config/glosmod/dzwieki, jeśli brak folderu muzyki).
pub fn sounds_dir() -> PathBuf {
    if let Some(d) = std::env::var_os("GLOSMOD_SOUNDS_DIR") {
        return PathBuf::from(d);
    }
    dirs::audio_dir()
        .map(|d| d.join("Glosmod"))
        .or_else(|| dirs::config_dir().map(|d| d.join("glosmod").join("dzwieki")))
        .unwrap_or_else(|| PathBuf::from("dzwieki"))
}

fn is_audio(p: &Path) -> bool {
    p.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| EXTENSIONS.contains(&e.to_ascii_lowercase().as_str()))
}

pub fn scan(dir: &Path) -> Vec<Sound> {
    let _ = std::fs::create_dir_all(dir);
    let mut v: Vec<Sound> = std::fs::read_dir(dir)
        .map(|rd| {
            rd.filter_map(|e| e.ok().map(|e| e.path()))
                .filter(|p| p.is_file() && is_audio(p))
                .map(|p| Sound {
                    name: p.file_stem().unwrap_or_default().to_string_lossy().into_owned(),
                    path: p,
                })
                .collect()
        })
        .unwrap_or_default();
    v.sort_by_key(|s| s.name.to_lowercase());
    v
}

/// Kopiuje przeciągnięte pliki do folderu dźwięków. Zwraca liczbę skopiowanych.
pub fn import(dir: &Path, files: &[PathBuf]) -> usize {
    let _ = std::fs::create_dir_all(dir);
    files
        .iter()
        .filter(|p| is_audio(p))
        .filter(|p| {
            let dst = dir.join(p.file_name().unwrap_or_default());
            dst == **p || std::fs::copy(p, dst).is_ok()
        })
        .count()
}

pub fn open_folder(dir: &Path) {
    let _ = std::fs::create_dir_all(dir);
    #[cfg(target_os = "windows")]
    let cmd = "explorer";
    #[cfg(target_os = "macos")]
    let cmd = "open";
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    let cmd = "xdg-open";
    let _ = std::process::Command::new(cmd).arg(dir).spawn();
}

/// Dekoduje plik do mono f32 w podanej częstotliwości próbkowania.
pub fn decode(path: &Path, rate: u32) -> Result<Vec<f32>> {
    let file = File::open(path).with_context(|| format!("otwieranie {}", path.display()))?;
    let mss = MediaSourceStream::new(Box::new(file), Default::default());
    let mut hint = Hint::new();
    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
        hint.with_extension(ext);
    }
    let probed = symphonia::default::get_probe()
        .format(&hint, mss, &FormatOptions::default(), &MetadataOptions::default())
        .context("nieznany format pliku")?;
    let mut format = probed.format;
    let track = format.default_track().ok_or_else(|| anyhow!("brak ścieżki audio"))?;
    let track_id = track.id;
    let src_rate = track.codec_params.sample_rate.unwrap_or(44100);
    let mut decoder =
        symphonia::default::get_codecs().make(&track.codec_params, &DecoderOptions::default())?;

    let limit = src_rate as usize * MAX_SECONDS;
    let mut mono: Vec<f32> = Vec::new();
    while mono.len() < limit {
        let packet = match format.next_packet() {
            Ok(p) => p,
            Err(SymError::IoError(e)) if e.kind() == std::io::ErrorKind::UnexpectedEof => break,
            Err(SymError::ResetRequired) => break,
            Err(e) => return Err(e.into()),
        };
        if packet.track_id() != track_id {
            continue;
        }
        let audio = match decoder.decode(&packet) {
            Ok(a) => a,
            Err(SymError::DecodeError(_)) => continue, // uszkodzona ramka – pomiń
            Err(e) => return Err(e.into()),
        };
        let spec = *audio.spec();
        let ch = spec.channels.count().max(1);
        let mut sb = SampleBuffer::<f32>::new(audio.capacity() as u64, spec);
        sb.copy_interleaved_ref(audio);
        let inv = 1.0 / ch as f32;
        mono.extend(sb.samples().chunks(ch).map(|f| f.iter().sum::<f32>() * inv));
    }
    Ok(resample(&mono, src_rate, rate))
}

/// Resampling liniowy (dla efektów dźwiękowych w zupełności wystarczy).
pub fn resample(x: &[f32], from: u32, to: u32) -> Vec<f32> {
    if from == to || x.is_empty() {
        return x.to_vec();
    }
    let step = from as f64 / to as f64;
    let n = ((x.len() as f64) / step).floor() as usize;
    (0..n)
        .map(|i| {
            let p = i as f64 * step;
            let j = p as usize;
            let f = (p - j as f64) as f32;
            let a = x[j];
            let b = *x.get(j + 1).unwrap_or(&a);
            a + (b - a) * f
        })
        .collect()
}

/// Pamięć podręczna zdekodowanych plików.
#[derive(Default)]
pub struct Cache {
    rate: u32,
    map: HashMap<PathBuf, Arc<Vec<f32>>>,
}

impl Cache {
    pub fn get(&mut self, path: &Path, rate: u32) -> Result<Arc<Vec<f32>>> {
        if rate != self.rate {
            self.map.clear();
            self.rate = rate;
        }
        if let Some(d) = self.map.get(path) {
            return Ok(d.clone());
        }
        let d = Arc::new(decode(path, rate)?);
        self.map.insert(path.to_owned(), d.clone());
        Ok(d)
    }

    pub fn clear(&mut self) {
        self.map.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write_wav(path: &Path, rate: u32, channels: u16, secs: f32, freq: f32) {
        let n = (rate as f32 * secs) as usize;
        let mut data = Vec::new();
        for i in 0..n {
            let v = (0.5 * (2.0 * std::f32::consts::PI * freq * i as f32 / rate as f32).sin() * 32767.0) as i16;
            for _ in 0..channels {
                data.extend_from_slice(&v.to_le_bytes());
            }
        }
        let mut h = Vec::new();
        let block = channels as u32 * 2;
        h.extend_from_slice(b"RIFF");
        h.extend_from_slice(&(36 + data.len() as u32).to_le_bytes());
        h.extend_from_slice(b"WAVEfmt ");
        h.extend_from_slice(&16u32.to_le_bytes());
        h.extend_from_slice(&1u16.to_le_bytes());
        h.extend_from_slice(&channels.to_le_bytes());
        h.extend_from_slice(&rate.to_le_bytes());
        h.extend_from_slice(&(rate * block).to_le_bytes());
        h.extend_from_slice(&(block as u16).to_le_bytes());
        h.extend_from_slice(&16u16.to_le_bytes());
        h.extend_from_slice(b"data");
        h.extend_from_slice(&(data.len() as u32).to_le_bytes());
        h.extend_from_slice(&data);
        std::fs::write(path, h).unwrap();
    }

    #[test]
    fn decodes_stereo_wav_and_resamples() {
        let dir = std::env::temp_dir().join(format!("glosmod-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("ton.wav");
        write_wav(&p, 44100, 2, 1.0, 1000.0);
        let y = decode(&p, 48000).unwrap();
        assert!((y.len() as i64 - 48000).abs() < 10, "długość {}", y.len());
        // przejścia przez zero ≈ 2 * 1000 na sekundę
        let zc = y.windows(2).filter(|w| w[0] < 0.0 && w[1] >= 0.0).count();
        assert!((zc as i64 - 1000).abs() < 5, "przejścia {zc}");
        let peak = y.iter().fold(0f32, |m, v| m.max(v.abs()));
        assert!((peak - 0.5).abs() < 0.02);
        assert_eq!(scan(&dir).len(), 1);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
