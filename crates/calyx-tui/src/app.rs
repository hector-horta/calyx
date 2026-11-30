use std::sync::Arc;

use crate::artwork::TerminalCoverArt;
use crate::messages::Msg;
use calyx_core::{
    CalyxResult, CatalogStore, NativeAudioEngine, PlaybackQueue, PlaybackStatus, RepeatMode,
    SessionConfig, StreamingBackend, Track, UserPlaylist,
};
use ratatui::widgets::ListState;

/// The streaming service behind the facade; the only place to swap it.
pub type Backend = calyx_core::AppleMusicBackend;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveView {
    Home,
    New,
    Radio,
    Library,
    Playlists,
    Queue,
    Help,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PhoneticMode {
    #[default]
    Dual,
    Phonetic,
    Original,
}

impl PhoneticMode {
    pub fn next(&self) -> Self {
        match self {
            Self::Dual => Self::Phonetic,
            Self::Phonetic => Self::Original,
            Self::Original => Self::Dual,
        }
    }
}

pub struct TuiApp {
    pub search_input: String,
    pub is_editing: bool,
    pub tracks: Vec<Track>,
    pub selected_index: usize,
    pub list_state: ListState,
    pub queue: PlaybackQueue,
    pub queue_state: ListState,
    pub playlists: Vec<UserPlaylist>,
    pub playlist_state: ListState,
    /// The user's radio stations (tab 3).
    pub(crate) stations: Vec<calyx_core::radio::Station>,
    pub(crate) station_state: ListState,
    /// The station playing, while it keeps the queue topped up.
    pub(crate) radio: Option<crate::radio::Radio>,
    /// The mood being typed in the 'v' prompt, while it is open.
    pub(crate) vibe_prompt: Option<String>,
    pub active_view: ActiveView,
    pub current_track: Option<Track>,
    pub current_artwork: Option<TerminalCoverArt>,
    pub current_lyrics: Vec<calyx_core::LyricLine>,
    pub language: calyx_core::Language,
    pub phonetic_mode: PhoneticMode,
    pub volume: f32,
    pub should_quit: bool,
    pub(crate) backend: Arc<Backend>,
    pub(crate) store: CatalogStore,
    pub(crate) audio: NativeAudioEngine,
    pub(crate) bg_tx: tokio::sync::mpsc::UnboundedSender<crate::bg_events::BgEvent>,
    pub(crate) bg_rx: tokio::sync::mpsc::UnboundedReceiver<crate::bg_events::BgEvent>,
    pub(crate) play_task: Option<tokio::task::JoinHandle<()>>,
    /// The next song, prepared and queued for gapless playback.
    pub(crate) gapless: crate::gapless::Gapless,
    /// A login window is open; a second one would fight over the CDP port.
    pub(crate) login_in_progress: bool,
    /// Next track being prefetched into the audio cache (spinner in the lists).
    pub(crate) caching: crate::spinner::Caching,
    /// Open 'm' picker (add the selected song to a playlist).
    pub(crate) picker: Option<crate::picker::PlaylistPicker>,
    /// The 'e' equalizer picker, while open.
    pub(crate) eq_picker: Option<crate::eq_picker::EqPicker>,
    /// The equalizer preset everything plays through.
    pub(crate) eq_preset: &'static calyx_core::eq_presets::Preset,
    /// Background work in progress (spinner and counter in the status line).
    pub(crate) activity: crate::activity::Activity,
    /// List replaced by an album opened with 'o' ('o' again goes back to it).
    pub(crate) album_back: Option<crate::album_view::SavedList>,
    /// Playlist whose songs are the visible list (opened with Enter in view 5).
    pub(crate) open_playlist: Option<UserPlaylist>,
    /// First 'd' on a playlist song: (library song id, when). A second 'd' confirms.
    pub(crate) pending_remove: Option<(String, std::time::Instant)>,
    /// Self-update driven by 'V' (ask, installing, installed).
    pub(crate) update: crate::update_install::UpdateState,
    /// Messages of the list and the player, each shown in its own place.
    pub(crate) zones: crate::zones::Zones,
    /// Number of the latest request for the track list (older results are dropped).
    pub(crate) list_seq: u64,
    /// What was last saved of the listening session (`listening.json`).
    pub(crate) listening_saver: crate::listening_sync::Saver,
    /// What is playing, published to the OS and `now_playing.json`.
    pub(crate) now_playing: crate::now_playing_sync::Publisher,
    /// Quality/source of the playing audio ("[AAC 256k | Cache]"), always visible.
    pub(crate) audio_hint: String,
}

impl TuiApp {
    pub fn new(storefront: Option<&str>) -> CalyxResult<Self> {
        let session = SessionConfig::load(storefront);
        let language = session
            .language
            .unwrap_or_else(calyx_core::Language::detect_system);
        let db_path = calyx_core::paths::catalog_db();
        // Versions before 0.1.7 kept the history next to where calyx was launched.
        // The WAL is only copied together with its own database file.
        if calyx_core::paths::adopt_legacy_file(std::path::Path::new("calyx_cache.db"), &db_path) {
            let wal = std::path::PathBuf::from(format!("{}-wal", db_path.display()));
            calyx_core::paths::adopt_legacy_file(std::path::Path::new("calyx_cache.db-wal"), &wal);
        }
        let store = CatalogStore::open_path(&db_path)?;
        let cached = store.search_tracks("", 50).unwrap_or_default();
        let mut list_state = ListState::default();
        list_state.select(Some(0));
        let mut queue_state = ListState::default();
        queue_state.select(Some(0));
        let (bg_tx, bg_rx) = tokio::sync::mpsc::unbounded_channel();

        let audio_cache = calyx_core::AudioCache::new(2 * 1024 * 1024 * 1024);
        let cache_bg = audio_cache.clone();
        tokio::task::spawn_blocking(move || {
            cache_bg.evict_if_needed();
        });
        // Errors that ask the user to act (expired session...) follow the UI language.
        calyx_core::error_text::set_ui_language(language);
        let backend = Arc::new(Backend::new(session, audio_cache)?);
        let backend_bg = backend.clone();
        tokio::spawn(async move {
            if let Err(e) = backend_bg.ensure_developer_token().await {
                tracing::debug!(error = %e, "developer token warm-up failed");
            }
        });

        Ok(Self {
            search_input: String::with_capacity(1024),
            is_editing: false,
            tracks: cached,
            selected_index: 0,
            playlists: Vec::new(),
            playlist_state: ListState::default(),
            stations: Vec::new(),
            station_state: ListState::default(),
            radio: None,
            vibe_prompt: None,
            list_state,
            queue: PlaybackQueue::new(),
            queue_state,
            active_view: ActiveView::Home,
            current_track: None,
            current_artwork: None,
            current_lyrics: Vec::new(),
            language,
            phonetic_mode: PhoneticMode::default(),
            volume: 0.85,
            should_quit: false,
            backend,
            store,
            audio: NativeAudioEngine::new()?,
            bg_tx,
            bg_rx,
            play_task: None,
            gapless: Default::default(),
            login_in_progress: false,
            caching: None,
            picker: None,
            eq_picker: None,
            eq_preset: calyx_core::eq_presets::find("flat"),
            activity: Default::default(),
            album_back: None,
            open_playlist: None,
            pending_remove: None,
            update: Default::default(),
            zones: Default::default(),
            list_seq: 0,
            listening_saver: Default::default(),
            now_playing: Default::default(),
            audio_hint: String::new(),
        })
    }

    pub fn selected_track(&self) -> Option<Track> {
        match self.active_view {
            ActiveView::Help | ActiveView::Playlists | ActiveView::Radio => None,
            ActiveView::Queue => self
                .queue
                .upcoming()
                .get(self.queue_state.selected().unwrap_or(0))
                .cloned(),
            _ => self.tracks.get(self.selected_index).cloned(),
        }
    }

    pub fn toggle_repeat(&mut self) -> RepeatMode {
        let mode = self.queue.toggle_repeat();
        self.say(Msg::Repeat(mode));
        mode
    }

    pub fn toggle_shuffle(&mut self) -> bool {
        let shuf = self.queue.toggle_shuffle();
        self.say(Msg::Shuffle(shuf));
        shuf
    }

    pub fn toggle_phonetic_mode(&mut self) {
        self.phonetic_mode = self.phonetic_mode.next();
        let text = match (self.language, self.phonetic_mode) {
            (calyx_core::Language::Es, PhoneticMode::Dual) => {
                "Modo Fonética: Dual (Original + Romaji/Pinyin)"
            }
            (calyx_core::Language::Es, PhoneticMode::Phonetic) => {
                "Modo Fonética: Solo Fonético (Romaji/Pinyin)"
            }
            (calyx_core::Language::Es, PhoneticMode::Original) => {
                "Modo Fonética: Desactivado (Solo Original)"
            }
            (calyx_core::Language::En, PhoneticMode::Dual) => {
                "Phonetic Mode: Dual (Original + Romaji/Pinyin)"
            }
            (calyx_core::Language::En, PhoneticMode::Phonetic) => {
                "Phonetic Mode: Phonetic Only (Romaji/Pinyin)"
            }
            (calyx_core::Language::En, PhoneticMode::Original) => {
                "Phonetic Mode: Off (Original Only)"
            }
        };
        self.zones.player.set_status(text.to_string());
    }

    pub fn toggle_language(&mut self) {
        self.language = self.language.toggle();
        calyx_core::error_text::set_ui_language(self.language);
        if let Err(e) = self.backend.set_language(self.language) {
            tracing::warn!(error = %e, "cannot save the language");
        }
        self.say(Msg::LanguageSet);
    }

    /// Shows `msg` in the current language, in the zone it is about (the
    /// list or the player, see zones.rs). Actions, errors and results become
    /// that zone's notice (reverse video); the rest is routine progress.
    pub fn say<'m>(&mut self, msg: impl Into<Msg<'m>>) {
        let msg = msg.into();
        let text = msg.text(self.language);
        let slot = self.zones.get_mut(msg.zone());
        if msg.tone() == Some(crate::notice::Tone::Error) {
            // Errors shown to the user also go to calyx.log, with their reason.
            tracing::warn!(message = %text, "error shown to the user");
        }
        match msg.tone() {
            Some(tone) => slot.notice = Some(crate::notice::Notice::new(text, tone)),
            None => slot.set_status(text),
        }
    }

    pub fn is_logged_in(&self) -> bool {
        self.backend.is_logged_in()
    }
    pub fn toggle_pause(&mut self) {
        self.audio.toggle_pause();
    }
    pub fn adjust_volume(&mut self, delta: f32) {
        self.volume = (self.volume + delta).clamp(0.0, 1.0);
        self.audio.set_volume(self.volume);
    }
    pub fn playback_status(&self) -> PlaybackStatus {
        self.audio.status()
    }
    pub fn current_spectrum(&self) -> calyx_core::SpectrumFrame {
        self.audio.current_spectrum()
    }
}
