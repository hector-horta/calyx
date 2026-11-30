//! Streaming facade: everything the UI needs from a music service.
//!
//! The TUI talks only to [`StreamingBackend`]; tokens, HTTP clients, the
//! audio cache and the stream-resolution strategy stay behind it.

use std::sync::{Arc, RwLock};

use crate::progress::LoadProgress;

use crate::api::AppleMusicClient;
use crate::audio_cache::AudioCache;
use crate::auth::SessionConfig;
use crate::error::CalyxResult;
use crate::library::UserPlaylist;
use crate::lyrics::LyricLine;
use crate::models::Track;
use crate::stream_resolver;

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

pub use crate::facade::StreamingBackend;

/// Apple Music implementation of the facade. Session and client live behind
/// locks so the backend can be shared (`Arc`) by background tasks; every
/// method works on cheap snapshots and never holds a lock across `.await`.
pub struct AppleMusicBackend {
    client: RwLock<AppleMusicClient>,
    session: RwLock<SessionConfig>,
    cache: AudioCache,
}

impl AppleMusicBackend {
    pub fn new(session: SessionConfig, cache: AudioCache) -> CalyxResult<Self> {
        let mut client = AppleMusicClient::new(&session.storefront)?;
        client.set_tokens(
            session.developer_token.clone(),
            session.media_user_token.clone(),
        );
        Ok(Self {
            client: RwLock::new(client),
            session: RwLock::new(session),
            cache,
        })
    }

    fn client(&self) -> AppleMusicClient {
        self.client
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }

    fn session(&self) -> SessionConfig {
        self.session
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }

    /// Applies `f` to the session and persists it.
    fn update_session(&self, f: impl FnOnce(&mut SessionConfig)) -> CalyxResult<()> {
        let mut session = self.session.write().unwrap_or_else(|e| e.into_inner());
        f(&mut session);
        session.save()
    }

    /// Persists the UI language in the session file.
    pub fn set_language(&self, language: crate::i18n::Language) -> CalyxResult<()> {
        self.update_session(|s| s.language = Some(language))
    }

    /// (developer token, user token, storefront) for the user-scoped endpoints.
    fn user_ctx(&self) -> (String, String, String) {
        let s = self.session();
        (
            s.developer_token.unwrap_or_default(),
            s.media_user_token.unwrap_or_default(),
            s.storefront,
        )
    }
}

/// Upper bounds for paginated user lists (100 items per request).
const MAX_LIBRARY_SONGS: usize = 1000;
const MAX_PLAYLISTS: usize = 300;
const MAX_PLAYLIST_TRACKS: usize = 1000;

impl StreamingBackend for AppleMusicBackend {
    fn service_name(&self) -> &'static str {
        "Apple Music"
    }

    fn is_logged_in(&self) -> bool {
        self.session().is_logged_in()
    }

    async fn search(&self, query: &str, limit: usize) -> CalyxResult<Vec<Track>> {
        self.client().search_catalog(query, limit).await
    }

    async fn fetch_stations(&self) -> CalyxResult<Vec<crate::radio::Station>> {
        crate::radio::fetch_stations(&self.client(), &self.user_ctx().1).await
    }

    async fn station_tracks(&self, station: &str, seed: Option<&Track>) -> CalyxResult<Vec<Track>> {
        let (client, user) = (self.client(), self.user_ctx().1);
        match (
            crate::radio::next_tracks(&client, &user, station).await,
            seed,
        ) {
            (Ok(tracks), _) if !tracks.is_empty() => Ok(tracks),
            (_, Some(seed)) => crate::radio::similar_artist_songs(&client, &seed.id).await,
            (res, None) => res,
        }
    }

    async fn fetch_section(&self, section: SectionType) -> CalyxResult<Vec<Track>> {
        self.client()
            .search_catalog(&section.search_query(), 25)
            .await
    }

    async fn fetch_user_library(&self, progress: Arc<LoadProgress>) -> CalyxResult<Vec<Track>> {
        let (dev, usr, sf) = self.user_ctx();
        crate::library::fetch_user_library_songs(
            self.client().http(),
            &dev,
            &usr,
            &sf,
            MAX_LIBRARY_SONGS,
            Some(&progress),
        )
        .await
    }

    async fn fetch_user_playlists(&self) -> CalyxResult<Vec<UserPlaylist>> {
        let (dev, usr, _) = self.user_ctx();
        crate::library::fetch_user_playlists(self.client().http(), &dev, &usr, MAX_PLAYLISTS).await
    }

    async fn fetch_playlist_tracks(
        &self,
        playlist_id: &str,
        progress: Arc<LoadProgress>,
    ) -> CalyxResult<Vec<Track>> {
        let (dev, usr, sf) = self.user_ctx();
        crate::library::fetch_playlist_tracks(
            self.client().http(),
            &dev,
            &usr,
            playlist_id,
            &sf,
            MAX_PLAYLIST_TRACKS,
            Some(&progress),
        )
        .await
    }

    async fn fetch_album_of(&self, track: &Track) -> CalyxResult<(String, Vec<Track>)> {
        let err = match crate::catalog_album::fetch_album_of(&self.client(), track).await {
            Ok(album) => return Ok(album),
            Err(e) => e,
        };
        // A replaced release: the catalog no longer has the song, the library
        // still has its album. On failure the catalog error is the one shown.
        let Some(lib_id) = track.library_id() else {
            return Err(err);
        };
        let (dev, usr, sf) = self.user_ctx();
        let http = self.client().http().clone();
        crate::library_album::fetch_library_album_of(&http, &dev, &usr, lib_id, &sf)
            .await
            .map_err(|_| err)
    }

    async fn add_album_to_library(&self, track: &Track) -> CalyxResult<()> {
        let (dev, usr, _) = self.user_ctx();
        crate::library::require_session(&dev, &usr)?;
        let client = self.client();
        let album_id = match crate::catalog_album::resolve_album_id(&client, track).await {
            Ok(id) => id,
            Err(err) => {
                let http = client.http();
                let explain = crate::library_album::explain_missing_album;
                return Err(explain(http, &dev, &usr, track, err).await);
            }
        };
        crate::library_write::add_album_to_library(client.http(), &dev, &usr, &album_id).await
    }

    async fn add_to_playlist(&self, playlist_id: &str, track: &Track) -> CalyxResult<()> {
        let (dev, usr, _) = self.user_ctx();
        let http = self.client().http().clone();
        // The library id keeps working when Apple drops the catalog id (500).
        let song_id = track.library_id().unwrap_or(&track.id);
        crate::library_write::add_track_to_playlist(&http, &dev, &usr, playlist_id, song_id).await
    }

    async fn remove_from_playlist(&self, playlist_id: &str, song_id: &str) -> CalyxResult<()> {
        let (dev, usr, _) = self.user_ctx();
        let http = self.client().http().clone();
        crate::playlist_edit::remove_from_playlist(&http, &dev, &usr, playlist_id, song_id).await
    }

    async fn create_playlist_with(&self, name: &str, track: &Track) -> CalyxResult<UserPlaylist> {
        let (dev, usr, _) = self.user_ctx();
        let http = self.client().http().clone();
        crate::playlist_create::create_playlist_with_track(&http, &dev, &usr, name, &track.id).await
    }

    async fn complete_track(&self, track: Track) -> Track {
        stream_resolver::complete_track(&self.client(), track).await
    }

    async fn resolve_audio(&self, track: &Track) -> CalyxResult<ResolvedAudio> {
        stream_resolver::resolve_audio(&self.client(), &self.session(), &self.cache, track).await
    }

    async fn prefetch_audio(&self, track: &Track) {
        stream_resolver::prefetch(&self.client(), &self.session(), &self.cache, track).await
    }

    async fn fetch_artwork(&self, url: &str) -> CalyxResult<Vec<u8>> {
        self.client().fetch_stream_bytes(url).await
    }

    async fn fetch_lyrics(&self, track: &Track) -> Vec<LyricLine> {
        let (dev, usr, sf) = self.user_ctx();
        let apple_ctx = (!dev.is_empty()).then_some((
            dev.as_str(),
            usr.as_str(),
            sf.as_str(),
            track.id.as_str(),
        ));
        crate::lyrics::fetch_track_lyrics(
            self.client().http(),
            &track.title,
            &track.artist,
            apple_ctx,
        )
        .await
    }

    async fn login(&self) -> CalyxResult<()> {
        let mut client = self.client();
        let (dev, user, storefront, guard) = client.login_and_verify_user().await?;
        self.update_session(|s| {
            s.developer_token = Some(dev);
            s.media_user_token = Some(user);
            s.storefront = storefront;
        })?;
        *self.client.write().unwrap_or_else(|e| e.into_inner()) = client;
        if let Some(guard) = guard {
            guard.kill_after_save().await;
        }
        Ok(())
    }

    async fn ensure_developer_token(&self) -> CalyxResult<()> {
        if self
            .session()
            .developer_token
            .is_some_and(|t| !t.is_empty())
        {
            return Ok(());
        }
        let mut client = self.client();
        let token = client.sync_developer_token().await?;
        self.update_session(|s| s.developer_token = Some(token))?;
        *self.client.write().unwrap_or_else(|e| e.into_inner()) = client;
        Ok(())
    }
}

#[cfg(test)]
#[path = "../tests/unit/backend.rs"]
mod tests;
