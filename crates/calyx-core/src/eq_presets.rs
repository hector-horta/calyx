//! The equalizer presets: a gain in dB for each of the 10 bands
//! (32 Hz → 16 kHz). A starting point, tuned by ear.

use crate::i18n::Language;

/// Centre frequency of each band, in Hz.
pub const BANDS_HZ: [f32; 10] = [
    32.0, 64.0, 125.0, 250.0, 500.0, 1_000.0, 2_000.0, 4_000.0, 8_000.0, 16_000.0,
];

/// A gain in dB per band.
pub type Gains = [f32; 10];

/// A named equalizer curve.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Preset {
    /// Saved in `listening.json`.
    pub id: &'static str,
    es: &'static str,
    en: &'static str,
    pub gains: Gains,
}

impl Preset {
    pub fn name(&self, lang: Language) -> &'static str {
        match lang {
            Language::Es => self.es,
            Language::En => self.en,
        }
    }

    /// True for the curve that changes nothing.
    pub fn is_flat(&self) -> bool {
        self.gains.iter().all(|g| *g == 0.0)
    }
}

const fn preset(id: &'static str, es: &'static str, en: &'static str, gains: Gains) -> Preset {
    Preset { id, es, en, gains }
}

/// Every preset, Flat first. Urbano puts the dembow kick at 64 Hz and lifts
/// the vocal presence; Hip-hop goes lower for the 808 and scoops the low mids.
pub const PRESETS: [Preset; 13] = [
    preset("flat", "Plano", "Flat", [0.0; 10]),
    preset(
        "bass",
        "Graves+",
        "Bass boost",
        [6.0, 5.0, 4.0, 2.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
    ),
    preset(
        "treble",
        "Agudos+",
        "Treble boost",
        [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 2.0, 4.0, 5.0, 6.0],
    ),
    preset(
        "vocal",
        "Voces",
        "Vocal",
        [-2.0, -2.0, -1.0, 1.0, 3.0, 4.0, 4.0, 3.0, 1.0, 0.0],
    ),
    preset(
        "rock",
        "Rock",
        "Rock",
        [4.0, 3.0, 2.0, 0.0, -1.0, -1.0, 1.0, 3.0, 4.0, 4.0],
    ),
    preset(
        "pop",
        "Pop",
        "Pop",
        [-1.0, 1.0, 3.0, 4.0, 3.0, 1.0, 0.0, 1.0, 2.0, 2.0],
    ),
    preset(
        "electronic",
        "Electrónica",
        "Electronic",
        [5.0, 4.0, 2.0, 0.0, -1.0, 1.0, 0.0, 2.0, 4.0, 5.0],
    ),
    preset(
        "urbano",
        "Urbano",
        "Urbano",
        [4.0, 6.0, 4.0, 1.0, -1.0, 0.0, 2.0, 3.0, 2.0, 1.0],
    ),
    preset(
        "hiphop",
        "Hip-hop",
        "Hip-hop",
        [5.0, 5.0, 3.0, 1.0, -1.0, -1.0, 1.0, 1.0, 2.0, 2.0],
    ),
    preset(
        "jazz",
        "Jazz",
        "Jazz",
        [3.0, 2.0, 1.0, 2.0, -1.0, -1.0, 0.0, 1.0, 2.0, 3.0],
    ),
    preset(
        "classical",
        "Clásica",
        "Classical",
        [3.0, 2.0, 1.0, 0.0, 0.0, 0.0, -1.0, 1.0, 2.0, 3.0],
    ),
    preset(
        "acoustic",
        "Acústico",
        "Acoustic",
        [3.0, 2.0, 1.0, 1.0, 2.0, 2.0, 3.0, 3.0, 2.0, 1.0],
    ),
    preset(
        "night",
        "Noche",
        "Late night",
        [3.0, 2.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 2.0, 2.0],
    ),
];

/// The preset saved as `id`, or Flat when there is none by that id.
pub fn find(id: &str) -> &'static Preset {
    PRESETS.iter().find(|p| p.id == id).unwrap_or(&PRESETS[0])
}

#[cfg(test)]
#[path = "../tests/unit/eq_presets.rs"]
mod tests;
