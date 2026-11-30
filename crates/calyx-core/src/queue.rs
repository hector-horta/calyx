use crate::models::Track;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum RepeatMode {
    #[default]
    Off,
    All,
    One,
}

impl RepeatMode {
    pub fn next_mode(&self) -> Self {
        match self {
            Self::Off => Self::All,
            Self::All => Self::One,
            Self::One => Self::Off,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct PlaybackQueue {
    upcoming: VecDeque<Track>,
    history: Vec<Track>,
    repeat_mode: RepeatMode,
    shuffle: bool,
    /// The song shuffle already picked to come next (see `plan_next`).
    next_pick: Option<String>,
    /// Bumped by every change, so a song staged for gapless can be checked.
    version: u64,
}

impl PlaybackQueue {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn enqueue_back(&mut self, track: Track) {
        self.version += 1;
        self.upcoming.push_back(track);
    }

    pub fn enqueue_next(&mut self, track: Track) {
        self.version += 1;
        self.upcoming.push_front(track);
    }

    pub fn remove(&mut self, index: usize) -> Option<Track> {
        self.version += 1;
        self.upcoming.remove(index)
    }

    pub fn clear(&mut self) {
        self.version += 1;
        self.next_pick = None;
        self.upcoming.clear();
        self.history.clear();
    }

    /// Changes with every change to the queue or its modes.
    pub fn version(&self) -> u64 {
        self.version
    }

    /// The song the automatic advance after `current` will play, decided
    /// now: with shuffle the random pick is kept, so `next_track` plays the
    /// same song (a pick that is still queued stays). Nothing changes when
    /// there is no next song.
    pub fn plan_next(&mut self, current: Option<&Track>) -> Option<Track> {
        if let Some(id) = &self.next_pick
            && let Some(t) = self.upcoming.iter().find(|t| &t.id == id)
        {
            return Some(t.clone());
        }
        let mut probe = self.clone();
        let next = probe.advance(current.cloned(), true)?;
        if self.shuffle && current.is_none_or(|c| c.id != next.id) {
            self.next_pick = Some(next.id.clone());
        }
        Some(next)
    }

    /// Automatic advance (track finished): honours Repeat One.
    pub fn next_track(&mut self, current: Option<Track>) -> Option<Track> {
        self.advance(current, true)
    }

    /// Manual skip by the user: always moves on, even with Repeat One.
    pub fn skip_track(&mut self, current: Option<Track>) -> Option<Track> {
        self.advance(current, false)
    }

    fn advance(&mut self, current: Option<Track>, honor_repeat_one: bool) -> Option<Track> {
        self.version += 1;
        let pick = self.next_pick.take();
        if honor_repeat_one
            && self.repeat_mode == RepeatMode::One
            && let Some(c) = current
        {
            return Some(c);
        }

        if let Some(c) = current {
            self.history.push(c);
        }

        if self.upcoming.is_empty() {
            if self.repeat_mode == RepeatMode::All && !self.history.is_empty() {
                self.upcoming = self.history.drain(..).collect();
            } else {
                return None;
            }
        }

        let picked = pick.and_then(|id| self.upcoming.iter().position(|t| t.id == id));
        if let Some(index) = picked.filter(|_| self.shuffle) {
            self.upcoming.remove(index)
        } else if self.shuffle && self.upcoming.len() > 1 {
            self.upcoming.remove(random_index(self.upcoming.len()))
        } else {
            self.upcoming.pop_front()
        }
    }

    pub fn previous_track(&mut self, current: Option<Track>) -> Option<Track> {
        self.version += 1;
        if self.history.is_empty() {
            return None;
        }
        if let Some(c) = current {
            self.upcoming.push_front(c);
        }
        self.history.pop()
    }

    pub fn toggle_repeat(&mut self) -> RepeatMode {
        self.version += 1;
        self.next_pick = None;
        self.repeat_mode = self.repeat_mode.next_mode();
        self.repeat_mode
    }

    pub fn toggle_shuffle(&mut self) -> bool {
        self.version += 1;
        self.next_pick = None;
        self.shuffle = !self.shuffle;
        self.shuffle
    }

    /// Sets the repeat mode (restoring a saved session).
    pub fn set_repeat_mode(&mut self, mode: RepeatMode) {
        self.version += 1;
        self.next_pick = None;
        self.repeat_mode = mode;
    }

    /// Turns shuffle on or off (restoring a saved session).
    pub fn set_shuffle(&mut self, on: bool) {
        self.version += 1;
        self.next_pick = None;
        self.shuffle = on;
    }

    pub fn repeat_mode(&self) -> RepeatMode {
        self.repeat_mode
    }

    pub fn is_shuffle(&self) -> bool {
        self.shuffle
    }

    pub fn upcoming(&self) -> &VecDeque<Track> {
        &self.upcoming
    }

    pub fn len(&self) -> usize {
        self.upcoming.len()
    }

    pub fn is_empty(&self) -> bool {
        self.upcoming.is_empty()
    }

    /// The next queued song: shuffle's pick once `plan_next` made it.
    pub fn peek_next(&self) -> Option<&Track> {
        let picked = self.next_pick.as_ref();
        picked
            .and_then(|id| self.upcoming.iter().find(|t| &t.id == id))
            .or_else(|| self.upcoming.front())
    }
}

/// A random index below `len` (0 for an empty list). Seeded by the standard
/// library's per-hasher random keys: the clock is not random enough (on
/// Windows its nanoseconds are always a multiple of 100).
pub(crate) fn random_index(len: usize) -> usize {
    use std::hash::{BuildHasher, Hasher};
    let random = std::collections::hash_map::RandomState::new()
        .build_hasher()
        .finish();
    (random % len.max(1) as u64) as usize
}

#[cfg(test)]
#[path = "../tests/unit/queue.rs"]
mod tests;
