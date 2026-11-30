//! Restores the listening session (queue, volume, shuffle, repeat, EQ) at start
//! and saves it while calyx runs: checked at most once a second, written
//! only when something changed, and once more on a clean exit.

use crate::app::TuiApp;
use calyx_core::listening::{Listening, MAX_TRACKS, SCHEMA, listening_file};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::time::{Duration, Instant};

/// How often the session is compared with the saved one.
const CHECK_EVERY: Duration = Duration::from_secs(1);

/// What was last written and when it was last compared.
#[derive(Default)]
pub struct Saver {
    written: Option<u64>,
    checked_at: Option<Instant>,
}

/// Changes whenever anything saved changes (song ids in order, modes, volume).
fn fingerprint(state: &Listening) -> u64 {
    let mut h = DefaultHasher::new();
    for track in &state.queue {
        track.id.hash(&mut h);
    }
    state.volume.to_bits().hash(&mut h);
    state.shuffle.hash(&mut h);
    (state.repeat as u8).hash(&mut h);
    state.eq.hash(&mut h);
    h.finish()
}

impl TuiApp {
    /// The session as it would be saved: the playing song first, then the queue.
    fn listening_snapshot(&self) -> Listening {
        let queue = self
            .current_track
            .iter()
            .chain(self.queue.upcoming().iter())
            .take(MAX_TRACKS)
            .cloned()
            .collect();
        Listening {
            schema: SCHEMA,
            volume: self.volume,
            shuffle: self.queue.is_shuffle(),
            repeat: self.queue.repeat_mode(),
            queue,
            eq: self.eq_preset.id.to_string(),
        }
    }

    /// Puts back the session the last run saved; nothing plays until asked.
    pub fn restore_listening(&mut self) {
        let Some(saved) = Listening::load(&listening_file()) else {
            return;
        };
        self.volume = saved.volume;
        self.audio.set_volume(saved.volume);
        self.queue.set_shuffle(saved.shuffle);
        self.queue.set_repeat_mode(saved.repeat);
        self.use_eq(calyx_core::eq_presets::find(&saved.eq));
        let count = saved.queue.len();
        for track in saved.queue {
            self.queue.enqueue_back(track);
        }
        // What was just loaded is already on disk: no need to write it again.
        self.listening_saver.written = Some(fingerprint(&self.listening_snapshot()));
        if count > 0 {
            self.say(crate::messages::Msg::QueueRestored(count));
        }
    }

    /// Saves the session when it changed, at most once a second (`force`
    /// skips the wait, for the last save on exit).
    pub fn save_listening(&mut self, force: bool) {
        if !force
            && self
                .listening_saver
                .checked_at
                .is_some_and(|t| t.elapsed() < CHECK_EVERY)
        {
            return;
        }
        self.listening_saver.checked_at = Some(Instant::now());
        let state = self.listening_snapshot();
        let print = fingerprint(&state);
        if self.listening_saver.written == Some(print) {
            return;
        }
        match state.save(&listening_file()) {
            Ok(()) => self.listening_saver.written = Some(print),
            Err(e) => tracing::warn!(error = %e, "could not save listening.json"),
        };
    }
}

#[cfg(test)]
#[path = "../tests/unit/listening_sync.rs"]
mod tests;
