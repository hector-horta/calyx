//! The plain types the streaming facade hands to the UI.

/// A curated section of the catalog (a fixed search behind it).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SectionType {
    Home,
    NewReleases,
}

/// Where a playable buffer came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AudioSource {
    Cache,
    FullStream,
    Preview,
}

/// Encoded audio ready to decode; `note` explains why a lower tier was used.
#[derive(Debug, Clone)]
pub struct ResolvedAudio {
    pub bytes: Vec<u8>,
    pub source: AudioSource,
    pub note: Option<String>,
}
