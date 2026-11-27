//! Gotowe głosy.

use crate::dsp::{FilterKind, VoiceSettings};

macro_rules! voice {
    ($($field:ident : $val:expr),* $(,)?) => {
        || VoiceSettings { $($field: $val,)* ..VoiceSettings::default() }
    };
}

pub type Preset = (&'static str, fn() -> VoiceSettings);

pub const PRESETS: &[Preset] = &[
    ("Normalny", voice!()),
    ("Wiewiórka", voice!(pitch: 8.0)),
    ("Dziecko", voice!(pitch: 4.0, filter: FilterKind::Bright)),
    ("Olbrzym", voice!(pitch: -5.0, reverb: 0.2, room: 0.7)),
    ("Demon", voice!(pitch: -8.0, drive: 0.35, reverb: 0.3, room: 0.85)),
    ("Robot", voice!(robot: 0.85, ring_mix: 0.3, ring_freq: 50.0)),
    ("Kosmita", voice!(pitch: 3.0, ring_mix: 0.5, ring_freq: 35.0, chorus: 0.6)),
    ("Radio", voice!(filter: FilterKind::Radio, drive: 0.25)),
    ("Telefon", voice!(filter: FilterKind::Telephone, crush: 0.25)),
    ("Jaskinia", voice!(reverb: 0.55, room: 0.95, echo: 0.2, echo_ms: 350.0)),
    ("Echo", voice!(echo: 0.45, echo_fb: 0.45)),
    ("Pod wodą", voice!(pitch: -1.0, filter: FilterKind::Muffled, chorus: 0.9)),
    ("8-bit", voice!(pitch: 2.0, crush: 0.75)),
    ("Duch", voice!(pitch: -2.0, chorus: 0.5, reverb: 0.6, room: 0.9, echo: 0.2)),
    ("Megafon", voice!(filter: FilterKind::Radio, drive: 0.6, reverb: 0.15)),
];
