//! Whether a catalog hit is the very recording of a song, not only a song
//! with the same name. The stream fallback caches what it accepts under the
//! original id, so a live take, a remix or a remaster must not pass.

use crate::models::Track;

/// Largest length difference between two copies of one recording.
const LENGTH_SLACK_MS: u64 = 3_000;

/// Words that open a note that is not a version: a credit ("feat. X",
/// "with X") or a release label ("Bonus Track").
const NOT_VERSIONS: [&str; 5] = ["feat", "ft", "featuring", "with", "bonus"];

/// Lowercase letters and digits, words joined by single spaces.
fn plain(s: &str) -> String {
    let kept: String = s
        .chars()
        .filter(|c| c.is_alphanumeric() || c.is_whitespace())
        .collect();
    kept.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The version notes of a title, sorted: each "(…)" or "[…]" part and what
/// follows " - " ("Live", "Radio Edit", "Remastered 2011"), minus `NOT_VERSIONS`.
fn version_tags(title: &str) -> Vec<String> {
    let lower = title.to_lowercase().replace(" - ", "(");
    let mut tags: Vec<String> = lower
        .split(['(', ')', '[', ']'])
        .skip(1)
        .map(plain)
        .filter(|tag| {
            let first = tag.split(' ').next().unwrap_or_default();
            !tag.is_empty() && !NOT_VERSIONS.contains(&first)
        })
        .collect();
    tags.sort();
    tags
}

/// Same song, same version notes, and lengths within `LENGTH_SLACK_MS`
/// (an unknown length never matches).
pub(crate) fn is_same_recording(a: &Track, b: &Track) -> bool {
    a.is_same_song(b)
        && a.duration_ms > 0
        && b.duration_ms > 0
        && a.duration_ms.abs_diff(b.duration_ms) <= LENGTH_SLACK_MS
        && version_tags(&a.title) == version_tags(&b.title)
}

#[cfg(test)]
#[path = "../tests/unit/song_match.rs"]
mod tests;
