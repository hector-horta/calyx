//! The listening session, saved so the next start picks it up: the queue
//! (the song that was playing goes first), volume, shuffle, repeat and the
//! equalizer preset, in
//! `listening.json` in the data dir. Loading is forgiving: a broken file is
//! ignored, the volume is clamped and invalid songs are dropped.

use crate::models::Track;
use crate::queue::RepeatMode;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Version of the JSON layout.
pub const SCHEMA: u32 = 1;
/// Most songs kept; a longer queue is cut when saved and when loaded.
pub const MAX_TRACKS: usize = 5_000;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Listening {
    pub schema: u32,
    pub volume: f32,
    pub shuffle: bool,
    pub repeat: RepeatMode,
    pub queue: Vec<Track>,
    /// Id of the equalizer preset (`eq_presets`); files from before it
    /// existed load as Flat.
    #[serde(default = "flat_eq")]
    pub eq: String,
}

fn flat_eq() -> String {
    "flat".to_string()
}

/// `listening.json` in calyx's data dir.
pub fn listening_file() -> PathBuf {
    crate::paths::data_dir().join("listening.json")
}

impl Listening {
    /// Loads a saved listening session from the given path, sanitizing it if necessary.
    pub fn load(path: &Path) -> Option<Self> {
        let text = std::fs::read_to_string(path).ok()?;
        let mut saved: Listening = serde_json::from_str(&text).ok()?;
        if saved.schema != SCHEMA {
            return None;
        }
        saved.volume = if saved.volume.is_finite() {
            saved.volume.clamp(0.0, 1.0)
        } else {
            0.85
        };
        saved.queue.retain(|t| t.validate().is_ok());
        saved.queue.truncate(MAX_TRACKS);
        Some(saved)
    }

    /// Writes the session as JSON atomically (temp file + rename): a calyx
    /// killed mid-write leaves the previous file whole.
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let temp = path.with_extension("json.tmp");
        let bytes = serde_json::to_vec(self).map_err(std::io::Error::other)?;
        std::fs::write(&temp, bytes)?;
        std::fs::rename(&temp, path)
    }
}

#[cfg(test)]
#[path = "../tests/unit/listening.rs"]
mod tests;
