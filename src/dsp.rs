//! Efekty audio w czasie rzeczywistym. Przetwarzanie blokami mono f32,
//! stan trzymany między blokami (bez trzasków na granicach).

use serde::{Deserialize, Serialize};
use std::f32::consts::PI;

// ---------------------------------------------------------------------------
// Ustawienia
// ---------------------------------------------------------------------------
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FilterKind {
    #[default]
    None,
    Radio,
    Telephone,
    Muffled,
    Bright,
}

impl FilterKind {
    pub const ALL: [FilterKind; 5] = [
        FilterKind::None,
        FilterKind::Radio,
        FilterKind::Telephone,
        FilterKind::Muffled,
        FilterKind::Bright,
    ];

    pub fn label(self) -> &'static str {
        match self {
            FilterKind::None => "Brak",
            FilterKind::Radio => "Radio",
            FilterKind::Telephone => "Telefon",
            FilterKind::Muffled => "Stłumiony",
            FilterKind::Bright => "Jasny",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct VoiceSettings {
    pub pitch: f32,     // półtony -12..12
    pub filter: FilterKind,
    pub drive: f32,     // 0..1
    pub crush: f32,     // 0..1
    pub robot: f32,     // 0..1
    pub ring_mix: f32,  // 0..1
    pub ring_freq: f32, // Hz
    pub chorus: f32,    // 0..1
    pub echo: f32,      // 0..1
    pub echo_ms: f32,
    pub echo_fb: f32,
    pub reverb: f32, // 0..1
    pub room: f32,   // 0..1
    pub gate_db: f32, // -80 = wyłączona
    pub volume: f32,  // 0..2
}

impl Default for VoiceSettings {
    fn default() -> Self {
        Self {
            pitch: 0.0,
            filter: FilterKind::None,
            drive: 0.0,
            crush: 0.0,
            robot: 0.0,
            ring_mix: 0.0,
            ring_freq: 90.0,
            chorus: 0.0,
            echo: 0.0,
            echo_ms: 280.0,
            echo_fb: 0.35,
            reverb: 0.0,
            room: 0.6,
            gate_db: -80.0,
            volume: 1.0,
        }
    }
}

// ---------------------------------------------------------------------------
// Linia opóźniająca
// ---------------------------------------------------------------------------
struct DelayLine {
    buf: Vec<f32>,
    mask: usize,
    w: usize,
}

impl DelayLine {
    fn new(min_len: usize) -> Self {
        let n = min_len.next_power_of_two().max(16);
        Self { buf: vec![0.0; n], mask: n - 1, w: 0 }
    }
    fn clear(&mut self) {
        self.buf.fill(0.0);
    }
    #[inline]
    fn push(&mut self, x: f32) {
        self.buf[self.w & self.mask] = x;
        self.w = self.w.wrapping_add(1);
    }
    /// Próbka zapisana `d` próbek temu (d = 1 -> ostatnio zapisana).
    #[inline]
    fn tap(&self, d: usize) -> f32 {
        self.buf[self.w.wrapping_sub(d) & self.mask]
    }
    /// Odczyt z interpolacją liniową, d >= 1.
    #[inline]
    fn tap_frac(&self, d: f32) -> f32 {
        let i = d.floor();
        let f = d - i;
        let i = i as usize;
        self.tap(i) * (1.0 - f) + self.tap(i + 1) * f
    }
}

// ---------------------------------------------------------------------------
// Biquad (RBJ)
// ---------------------------------------------------------------------------
#[derive(Clone, Copy, Default)]
struct Biquad {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
    z1: f32,
    z2: f32,
}

impl Biquad {
    fn new(sr: f32, freq: f32, q: f32, highpass: bool) -> Self {
        let w0 = 2.0 * PI * freq / sr;
        let (s, c) = w0.sin_cos();
        let alpha = s / (2.0 * q);
        let a0 = 1.0 + alpha;
        let (b0, b1, b2) = if highpass {
            ((1.0 + c) / 2.0, -(1.0 + c), (1.0 + c) / 2.0)
        } else {
            ((1.0 - c) / 2.0, 1.0 - c, (1.0 - c) / 2.0)
        };
        Self {
            b0: b0 / a0,
            b1: b1 / a0,
            b2: b2 / a0,
            a1: -2.0 * c / a0,
            a2: (1.0 - alpha) / a0,
            z1: 0.0,
            z2: 0.0,
        }
    }
    #[inline]
    fn run(&mut self, x: f32) -> f32 {
        let y = self.b0 * x + self.z1;
        self.z1 = self.b1 * x - self.a1 * y + self.z2;
        self.z2 = self.b2 * x - self.a2 * y;
        y
    }
}

fn filter_chain(sr: f32, kind: FilterKind) -> Vec<Biquad> {
    const Q: f32 = std::f32::consts::FRAC_1_SQRT_2;
    let mut v = Vec::new();
    let mut add = |n: usize, f: f32, hp: bool| {
        for _ in 0..n {
            v.push(Biquad::new(sr, f, Q, hp));
        }
    };
    match kind {
        FilterKind::None => {}
        FilterKind::Radio => {
            add(2, 450.0, true);
            add(2, 3000.0, false);
        }
        FilterKind::Telephone => {
            add(3, 300.0, true);
            add(3, 3400.0, false);
        }
        FilterKind::Muffled => add(2, 700.0, false),
        FilterKind::Bright => add(1, 300.0, true),
    }
    v
}

// ---------------------------------------------------------------------------
// Freeverb
// ---------------------------------------------------------------------------
struct Comb {
    dl: DelayLine,
    len: usize,
    store: f32,
}
struct Allpass {
    dl: DelayLine,
    len: usize,
}

struct Reverb {
    combs: Vec<Comb>,
    allpasses: Vec<Allpass>,
}

impl Reverb {
    fn new(sr: f32) -> Self {
        let k = sr / 44100.0;
        let combs = [1116, 1188, 1277, 1356, 1422, 1491, 1557, 1617]
            .iter()
            .map(|&d| {
                let len = (d as f32 * k) as usize;
                Comb { dl: DelayLine::new(len + 1), len, store: 0.0 }
            })
            .collect();
        let allpasses = [556, 441, 341, 225]
            .iter()
            .map(|&d| {
                let len = (d as f32 * k) as usize;
                Allpass { dl: DelayLine::new(len + 1), len }
            })
            .collect();
        Self { combs, allpasses }
    }
    fn clear(&mut self) {
        for c in &mut self.combs {
            c.dl.clear();
            c.store = 0.0;
        }
        for a in &mut self.allpasses {
            a.dl.clear();
        }
    }
    #[inline]
    fn run(&mut self, x: f32, room: f32) -> f32 {
        let fb = 0.7 + 0.28 * room.clamp(0.0, 1.0);
        let damp = 0.4;
        let input = x * 0.015;
        let mut out = 0.0;
        for c in &mut self.combs {
            let y = c.dl.tap(c.len);
            c.store = y * (1.0 - damp) + c.store * damp;
            c.dl.push(input + c.store * fb);
            out += y;
        }
        for a in &mut self.allpasses {
            let bo = a.dl.tap(a.len);
            a.dl.push(out + bo * 0.5);
            out = bo - out;
        }
        out * 3.0
    }
}

// ---------------------------------------------------------------------------
// Procesor
// ---------------------------------------------------------------------------
#[derive(Default, Clone, Copy)]
struct Active {
    gate: bool,
    pitch: bool,
    filter: bool,
    crush: bool,
    robot: bool,
    ring: bool,
    chorus: bool,
    echo: bool,
    reverb: bool,
}

pub struct VoiceProcessor {
    sr: f32,
    active: Active,
    // bramka
    gate_gain: f32,
    gate_open: bool,
    // pitch
    pitch_dl: DelayLine,
    pitch_phase: f32,
    pitch_win: f32,
    // filtr
    filter_kind: FilterKind,
    filters: Vec<Biquad>,
    // bitcrusher
    crush_n: u32,
    crush_last: f32,
    // robot
    robot_dl: DelayLine,
    robot_len: usize,
    // ring mod
    ring_phase: f32,
    // chorus
    chorus_dl: DelayLine,
    chorus_lfo: f32,
    // echo
    echo_dl: DelayLine,
    // pogłos
    reverb: Reverb,
}

/// Pierwsze wejście w efekt po wyłączeniu czyści jego stan.
macro_rules! enter {
    ($self:ident, $flag:ident, $on:expr, $reset:block) => {{
        let on = $on;
        if on && !$self.active.$flag $reset
        $self.active.$flag = on;
        on
    }};
}

impl VoiceProcessor {
    pub fn new(sample_rate: u32) -> Self {
        let sr = sample_rate as f32;
        Self {
            sr,
            active: Active::default(),
            gate_gain: 1.0,
            gate_open: true,
            pitch_dl: DelayLine::new((sr * 0.1) as usize),
            pitch_phase: 0.0,
            pitch_win: sr * 0.045,
            filter_kind: FilterKind::None,
            filters: Vec::new(),
            crush_n: 0,
            crush_last: 0.0,
            robot_dl: DelayLine::new((sr * 0.02) as usize),
            robot_len: (sr * 0.0085) as usize,
            ring_phase: 0.0,
            chorus_dl: DelayLine::new((sr * 0.05) as usize),
            chorus_lfo: 0.0,
            echo_dl: DelayLine::new((sr * 1.6) as usize),
            reverb: Reverb::new(sr),
        }
    }

    pub fn process(&mut self, buf: &mut [f32], s: &VoiceSettings, bypass: bool) {
        if !bypass {
            self.gate(buf, s);
            self.effects(buf, s);
        }
        for x in buf.iter_mut() {
            *x = soft_clip(*x * s.volume);
        }
    }

    fn gate(&mut self, buf: &mut [f32], s: &VoiceSettings) {
        let on = enter!(self, gate, s.gate_db > -79.5, {
            self.gate_gain = 1.0;
            self.gate_open = true;
        });
        if !on || buf.is_empty() {
            return;
        }
        let rms = (buf.iter().map(|x| x * x).sum::<f32>() / buf.len() as f32 + 1e-12).sqrt();
        let db = 20.0 * rms.log10();
        if self.gate_open && db < s.gate_db - 4.0 {
            self.gate_open = false;
        } else if !self.gate_open && db > s.gate_db {
            self.gate_open = true;
        }
        let blk = buf.len() as f32 / self.sr;
        let (target, tau) = if self.gate_open { (1.0, 0.003) } else { (0.0, 0.12) };
        let new = self.gate_gain + (target - self.gate_gain) * (1.0 - (-blk / tau).exp());
        let n = buf.len() as f32;
        for (i, x) in buf.iter_mut().enumerate() {
            *x *= self.gate_gain + (new - self.gate_gain) * i as f32 / n;
        }
        self.gate_gain = new;
    }

    fn effects(&mut self, buf: &mut [f32], s: &VoiceSettings) {
        let sr = self.sr;
        let pitch_on = enter!(self, pitch, s.pitch.abs() > 0.01, {
            self.pitch_dl.clear();
            self.pitch_phase = 0.0;
        });
        let filter_on = enter!(self, filter, s.filter != FilterKind::None, {
            self.filter_kind = FilterKind::None;
        });
        if filter_on && s.filter != self.filter_kind {
            self.filters = filter_chain(sr, s.filter);
            self.filter_kind = s.filter;
        }
        let crush_on = enter!(self, crush, s.crush > 0.001, {
            self.crush_n = 0;
            self.crush_last = 0.0;
        });
        let robot_on = enter!(self, robot, s.robot > 0.001, { self.robot_dl.clear(); });
        let ring_on = enter!(self, ring, s.ring_mix > 0.001, { self.ring_phase = 0.0; });
        let chorus_on = enter!(self, chorus, s.chorus > 0.001, {
            self.chorus_dl.clear();
            self.chorus_lfo = 0.0;
        });
        let echo_on = enter!(self, echo, s.echo > 0.001, { self.echo_dl.clear(); });
        let reverb_on = enter!(self, reverb, s.reverb > 0.001, { self.reverb.clear(); });

        // stałe na blok
        let ratio = 2f32.powf(s.pitch / 12.0);
        let pitch_step = (1.0 - ratio) / self.pitch_win;
        let drive = 1.0 + s.drive * 24.0;
        let drive_norm = 0.8 / drive.tanh();
        let drive_mix = (s.drive * 2.0).min(1.0);
        let crush_levels = 2f32.powf(15.0 - s.crush * 12.0);
        let crush_factor = 1 + (s.crush * 11.0) as u32;
        let robot_fb = 0.5 + 0.4 * s.robot;
        let ring_inc = 2.0 * PI * s.ring_freq / sr;
        let chorus_inc = 2.0 * PI * 0.8 / sr;
        let (ch_base, ch_depth) = (0.018 * sr, 0.004 * sr);
        let chorus_m = s.chorus * 0.6;
        let echo_len = ((s.echo_ms.clamp(20.0, 1500.0) / 1000.0) * sr) as usize;
        let echo_fb = s.echo_fb.clamp(0.0, 0.9);

        for x in buf.iter_mut() {
            let mut v = *x;

            if pitch_on {
                self.pitch_dl.push(v);
                self.pitch_phase = (self.pitch_phase + pitch_step).rem_euclid(1.0);
                let mut out = 0.0;
                for off in [0.0f32, 0.5] {
                    let p = (self.pitch_phase + off) % 1.0;
                    let g = (PI * p).sin();
                    out += g * g * self.pitch_dl.tap_frac(p * self.pitch_win + 1.0);
                }
                v = out;
            }
            if filter_on {
                for f in &mut self.filters {
                    v = f.run(v);
                }
            }
            if s.drive > 0.001 {
                let wet = (v * drive).tanh() * drive_norm;
                v = v * (1.0 - drive_mix) + wet * drive_mix;
            }
            if crush_on {
                if self.crush_n % crush_factor == 0 {
                    self.crush_last = v;
                }
                self.crush_n = self.crush_n.wrapping_add(1);
                v = (self.crush_last * crush_levels).round() / crush_levels;
            }
            if robot_on {
                let yd = self.robot_dl.tap(self.robot_len);
                self.robot_dl.push(v + robot_fb * yd);
                let wet = (v + yd) * (1.0 - robot_fb) * 1.6;
                v = v * (1.0 - s.robot) + wet * s.robot;
            }
            if ring_on {
                v = v * (1.0 - s.ring_mix) + v * self.ring_phase.sin() * s.ring_mix;
                self.ring_phase = (self.ring_phase + ring_inc) % (2.0 * PI);
            }
            if chorus_on {
                self.chorus_dl.push(v);
                let l = self.chorus_lfo;
                let wet = 0.5
                    * (self.chorus_dl.tap_frac(ch_base + ch_depth * l.sin())
                        + self.chorus_dl.tap_frac(ch_base * 1.3 + ch_depth * (l + 2.1).sin()));
                self.chorus_lfo = (l + chorus_inc) % (2.0 * PI);
                v = v * (1.0 - chorus_m) + wet * chorus_m * 1.2;
            }
            if echo_on {
                let yd = self.echo_dl.tap(echo_len);
                self.echo_dl.push(v + echo_fb * yd);
                v += yd * s.echo;
            }
            if reverb_on {
                let wet = self.reverb.run(v, s.room);
                v = v * (1.0 - 0.5 * s.reverb) + wet * s.reverb;
            }
            *x = v;
        }
    }
}

#[inline]
pub fn soft_clip(x: f32) -> f32 {
    const KNEE: f32 = 0.8;
    let a = x.abs();
    if a <= KNEE {
        x
    } else {
        x.signum() * (KNEE + (1.0 - KNEE) * ((a - KNEE) / (1.0 - KNEE)).tanh())
    }
}

// ---------------------------------------------------------------------------
#[cfg(test)]
mod tests {
    use super::*;
    use crate::presets::PRESETS;

    const SR: u32 = 48000;
    const BLOCK: usize = 256;

    fn run(s: &VoiceSettings, input: &[f32]) -> Vec<f32> {
        let mut p = VoiceProcessor::new(SR);
        let mut out = input.to_vec();
        for chunk in out.chunks_mut(BLOCK) {
            p.process(chunk, s, false);
        }
        out
    }

    /// Najsilniejsza częstotliwość 100..1200 Hz (Goertzel co 1 Hz).
    fn dominant(y: &[f32]) -> f32 {
        let mut best = (0.0, 0.0);
        for f in 100..1200 {
            let w = 2.0 * std::f64::consts::PI * f as f64 / SR as f64;
            let c = 2.0 * w.cos();
            let (mut s1, mut s2) = (0.0f64, 0.0f64);
            for &x in y {
                let s0 = x as f64 + c * s1 - s2;
                s2 = s1;
                s1 = s0;
            }
            let p = s1 * s1 + s2 * s2 - c * s1 * s2;
            if p > best.1 {
                best = (f as f32, p);
            }
        }
        best.0
    }

    fn sine(freq: f32, secs: f32) -> Vec<f32> {
        (0..(SR as f32 * secs) as usize)
            .map(|i| 0.5 * (2.0 * PI * freq * i as f32 / SR as f32).sin())
            .collect()
    }

    #[test]
    fn pitch_shift_hits_target_frequency() {
        let x = sine(220.0, 1.5);
        for semis in [-7.0f32, -3.0, 4.0, 8.0] {
            let s = VoiceSettings { pitch: semis, ..Default::default() };
            let y = run(&s, &x);
            let f = dominant(&y[SR as usize / 2..]);
            let expected = 220.0 * 2f32.powf(semis / 12.0);
            assert!((f - expected).abs() / expected < 0.03, "{semis}: {f} vs {expected}");
        }
    }

    #[test]
    fn presets_are_finite_bounded_audible_and_fast() {
        // deterministyczny szum
        let mut seed = 12345u32;
        let x: Vec<f32> = (0..SR as usize * 2)
            .map(|_| {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                (seed as f32 / u32::MAX as f32 - 0.5) * 0.6
            })
            .collect();
        for (name, make) in PRESETS {
            let s = make();
            let t = std::time::Instant::now();
            let y = run(&s, &x);
            let per_block = t.elapsed().as_secs_f64() / (x.len() / BLOCK) as f64;
            assert!(y.iter().all(|v| v.is_finite()), "{name}: NaN");
            assert!(y.iter().all(|v| v.abs() <= 1.0), "{name}: przester");
            let rms = (y.iter().map(|v| v * v).sum::<f32>() / y.len() as f32).sqrt();
            assert!(rms > 0.01, "{name}: cisza");
            assert!(per_block < 0.002, "{name}: {:.3} ms/blok", per_block * 1e3);
        }
    }

    #[test]
    fn gate_silences_quiet_input() {
        let x = vec![1e-4f32; SR as usize];
        let s = VoiceSettings { gate_db: -40.0, ..Default::default() };
        let y = run(&s, &x);
        assert!(y[SR as usize / 2..].iter().all(|v| v.abs() < 1e-5));
    }

    #[test]
    fn normal_is_transparent() {
        let x = sine(330.0, 0.5);
        let y = run(&VoiceSettings::default(), &x);
        assert!(x.iter().zip(&y).all(|(a, b)| (a - b).abs() < 1e-7));
    }
}
