//! Moving within the playing song: ←/→ jump `SEEK_STEP`, and the OS media
//! controls can seek or ask for a position.

use crate::app::TuiApp;
use std::time::Duration;

/// How far ←/→ (and a plain media-key seek) jump.
pub const SEEK_STEP: Duration = Duration::from_secs(10);

impl TuiApp {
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
