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
