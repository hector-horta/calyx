//! Platform-independent MPRIS event and metadata types.

use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeekDir {
    Forward,
    Backward,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MediaPosition(pub Duration);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MediaEvent {
    Play,
    Pause,
    Toggle,
    Stop,
    Next,
    Previous,
    Seek(SeekDir),
    SeekBy(SeekDir, Duration),
    SetPosition(MediaPosition),
}

/// How far (µs) a position may stray from the extrapolated one before it
/// counts as a seek: updates arrive about once a second.
const JUMP_TOLERANCE_US: u64 = 2_000_000;

/// Whether `now_us` left the timeline clients extrapolate from the last
/// update (`last_us`, `elapsed_us` ago, moving only if it was playing).
pub fn position_jumped(last_us: i64, was_playing: bool, elapsed_us: i64, now_us: i64) -> bool {
    let expected = if was_playing {
        last_us.saturating_add(elapsed_us)
    } else {
        last_us
    };
    now_us.abs_diff(expected) > JUMP_TOLERANCE_US
}

/// Sanitizes an Apple Music track ID into a valid D-Bus object path segment.
pub fn sanitize_track_id(track_id: &str) -> String {
    let mut out = String::with_capacity(track_id.len());
    for ch in track_id.chars() {
        if ch.is_ascii_alphanumeric() || ch == '_' {
            out.push(ch);
        } else {
            out.push('_');
        }
    }
    if out.is_empty() {
        out.push('0');
    }
    out
}

#[cfg(test)]
#[path = "../tests/unit/types.rs"]
mod tests;
