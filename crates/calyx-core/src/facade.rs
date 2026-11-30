//! The streaming facade contract: everything the UI needs from a music service.

use crate::backend::{ResolvedAudio, SectionType};
use crate::error::CalyxResult;
use crate::library::UserPlaylist;
use crate::lyrics::LyricLine;
use crate::models::Track;
use crate::progress::LoadProgress;
use std::sync::Arc;

pub trait StreamingBackend: Send + Sync + 'static {
    /// Human-readable service name.
    fn service_name(&self) -> &'static str;
    /// Whether a user session is available.
    fn is_logged_in(&self) -> bool;
    /// Catalog search.
    fn search(
        &self,
        query: &str,
        limit: usize,
    ) -> impl std::future::Future<Output = CalyxResult<Vec<Track>>> + Send;
    /// The user's stations: their personal one, then the recently played.
    fn fetch_stations(
        &self,
    ) -> impl std::future::Future<Output = CalyxResult<Vec<crate::radio::Station>>> + Send;
    /// The next songs of `station`; when it does not answer and `seed` is
    /// given, top songs of artists similar to the seed's.
    fn station_tracks(
        &self,
        station: &str,
        seed: Option<&Track>,
    ) -> impl std::future::Future<Output = CalyxResult<Vec<Track>>> + Send;
    /// Page `page` of a mix of Apple's editorial playlists for `mood`
    /// (empty once they run out).
    fn vibe_tracks(
        &self,
        mood: &str,
        page: usize,
    ) -> impl std::future::Future<Output = CalyxResult<Vec<Track>>> + Send;
    /// Curated section (home, new releases).
    fn fetch_section(
        &self,
        section: SectionType,
    ) -> impl std::future::Future<Output = CalyxResult<Vec<Track>>> + Send;
    /// Songs in the user's library.
    /// `progress` is updated page by page while it loads.
    fn fetch_user_library(
        &self,
        progress: Arc<LoadProgress>,
    ) -> impl std::future::Future<Output = CalyxResult<Vec<Track>>> + Send;
    /// The user's playlists.
    fn fetch_user_playlists(
        &self,
    ) -> impl std::future::Future<Output = CalyxResult<Vec<UserPlaylist>>> + Send;
    /// Tracks of one playlist.
    fn fetch_playlist_tracks(
        &self,
        playlist_id: &str,
        progress: Arc<LoadProgress>,
    ) -> impl std::future::Future<Output = CalyxResult<Vec<Track>>> + Send;
    /// Name and songs of the album `track` belongs to.
    fn fetch_album_of(
        &self,
        track: &Track,
    ) -> impl std::future::Future<Output = CalyxResult<(String, Vec<Track>)>> + Send;
    /// Adds the album `track` belongs to to the user's library (needs login).
    fn add_album_to_library(
        &self,
        track: &Track,
    ) -> impl std::future::Future<Output = CalyxResult<()>> + Send;
    /// Appends `track` to one of the user's library playlists (needs login).
    fn add_to_playlist(
        &self,
        playlist_id: &str,
        track: &Track,
    ) -> impl std::future::Future<Output = CalyxResult<()>> + Send;
    /// Removes a library song (`i.…` id) from one of the user's playlists (needs login).
    fn remove_from_playlist(
        &self,
        playlist_id: &str,
        song_id: &str,
    ) -> impl std::future::Future<Output = CalyxResult<()>> + Send;
    /// Creates a playlist named `name` with `track` already in it (needs login).
    fn create_playlist_with(
        &self,
        name: &str,
        track: &Track,
    ) -> impl std::future::Future<Output = CalyxResult<UserPlaylist>> + Send;
    /// Fills missing preview/artwork URLs from the catalog.
    fn complete_track(&self, track: Track) -> impl std::future::Future<Output = Track> + Send;
    /// Playable audio: cache, then full stream, then preview.
    fn resolve_audio(
        &self,
        track: &Track,
    ) -> impl std::future::Future<Output = CalyxResult<ResolvedAudio>> + Send;
    /// Caches the full stream ahead of time (best effort).
    fn prefetch_audio(&self, track: &Track) -> impl std::future::Future<Output = ()> + Send;
    /// Raw cover-art bytes.
    fn fetch_artwork(
        &self,
        url: &str,
    ) -> impl std::future::Future<Output = CalyxResult<Vec<u8>>> + Send;
    /// Synced lyrics; empty when none exist.
    fn fetch_lyrics(
        &self,
        track: &Track,
    ) -> impl std::future::Future<Output = Vec<LyricLine>> + Send;
    /// Interactive login; persists the new session.
    fn login(&self) -> impl std::future::Future<Output = CalyxResult<()>> + Send;
    /// Fetches the public developer token if the session has none.
    fn ensure_developer_token(&self) -> impl std::future::Future<Output = CalyxResult<()>> + Send;
}
