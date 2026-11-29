//! Where the playing song is and how long it lasts; moving within it: ←/→
//! jump `SEEK_STEP`, and the OS media controls can seek or ask for a position.

use crate::app::TuiApp;
use calyx_core::PlaybackStatus;
use std::time::Duration;

/// How far ←/→ (and a plain media-key seek) jump.
pub const SEEK_STEP: Duration = Duration::from_secs(10);

/// The length to show: the audio actually loaded (a 30 s preview is 30 s)
/// while it plays or is paused; the song's catalog length otherwise.
pub fn shown_length(status: PlaybackStatus, audio: Duration, catalog_ms: u64) -> Duration {
    let loaded = matches!(status, PlaybackStatus::Playing | PlaybackStatus::Paused);
    if (loaded && !audio.is_zero()) || catalog_ms == 0 {
        audio
    } else {
        Duration::from_millis(catalog_ms)
    }
}

impl TuiApp {
    /// (elapsed, length) of the playing song.
    pub fn playback_progress(&self) -> (Duration, Duration) {
        let (elapsed, audio) = self.audio.progress();
        let catalog_ms = self.current_track.as_ref().map_or(0, |t| t.duration_ms);
        (
            elapsed,
            shown_length(self.audio.status(), audio, catalog_ms),
        )
    }

    /// Jumps `step` forward, or backward when `back` (clamped to the song).
    pub fn seek_by(&mut self, step: Duration, back: bool) {
        let (elapsed, _) = self.audio.progress();
        let to = if back {
            elapsed.saturating_sub(step)
        } else {
            elapsed.saturating_add(step)
        };
        self.seek_to(to);
    }

    /// Jumps to `to`, and tells the OS controls and now_playing.json at once.
    pub fn seek_to(&mut self, to: Duration) {
        self.audio.seek(to);
        self.now_playing.position_jumped();
    }
}

#[cfg(test)]
#[path = "../tests/unit/seek.rs"]
mod tests;
