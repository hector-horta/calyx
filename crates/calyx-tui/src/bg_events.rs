//! Results of background work (network, decoding) delivered to the UI thread.
//! Handlers only touch app state; nothing here awaits.

use crate::app::{ActiveView, TuiApp};
use crate::artwork::TerminalCoverArt;
use crate::messages::{ListKind, Msg};
use crate::messages_picker::PickerMsg;
use calyx_core::{AudioSource, DecodedTrack, LyricLine, ResolvedAudio, Track, UserPlaylist};

pub enum BgEvent {
    /// A result for the track list, tagged with its request number
    /// (see `spawn_list_event`); an outdated one is dropped.
    List(u64, Box<BgEvent>),
    AudioReady(Track, Result<ResolvedAudio, String>, Vec<LyricLine>),
    AudioDecoded(Track, Result<DecodedTrack, String>, Vec<LyricLine>, String),
    ArtworkReady(String, TerminalCoverArt),
    /// Search, curated sections and the user library.
    TracksReady {
        view: ActiveView,
        kind: ListKind,
        res: Result<Vec<Track>, String>,
    },
    PlaylistsReady(Result<Vec<UserPlaylist>, String>),
    /// The user's stations (tab 3).
    StationsReady(Result<Vec<calyx_core::radio::Station>, String>),
    /// A batch of songs of a station (id); `true` for its first batch.
    RadioTracks(String, Result<Vec<Track>, String>, bool),
    /// A playlist opened with Enter (browse its tracks).
    PlaylistOpened(UserPlaylist, Result<Vec<Track>, String>),
    /// A playlist started with 'p' (queue all and play).
    PlaylistReady(String, Result<Vec<Track>, String>),
    LoginDone(Result<(), String>),
    /// Album opened with 'o': its name and songs.
    AlbumOpened(Result<(String, Vec<Track>), String>),
    /// Result of adding a song to a playlist from the 'm' picker.
    AddedToPlaylist {
        title: String,
        playlist: String,
        res: Result<(), String>,
    },
    /// Result of creating a playlist (with the song in it) from the 'm' picker.
    PlaylistCreated {
        title: String,
        name: String,
        res: Result<UserPlaylist, String>,
    },
    /// Result of removing a song ('d' twice) from an opened playlist.
    RemovedFromPlaylist {
        playlist_id: String,
        playlist: String,
        song_id: String,
        title: String,
        res: Result<(), String>,
    },
    /// Result of 'f' (album name, outcome).
    AlbumAddedToLibrary(String, Result<(), String>),
    /// The next song is prepared (or failed to): see `gapless.rs`.
    NextReady(Track, crate::gapless::NextAudio, Vec<LyricLine>),
    /// Result of installing release `tag` over the binary ('V' twice).
    UpdateInstalled(&'static str, Result<(), String>),
}

/// Quality hint shown in the status line for a resolved buffer.
pub(crate) fn audio_hint(audio: &ResolvedAudio, lang: calyx_core::Language) -> String {
    match audio.source {
        AudioSource::Cache => Msg::HintCache,
        AudioSource::FullStream => Msg::HintFull,
        AudioSource::Preview => Msg::HintPreview(audio.note.as_deref()),
    }
    .text(lang)
}

impl TuiApp {
    pub fn poll_bg_events(&mut self) {
        while let Ok(ev) = self.bg_rx.try_recv() {
            self.handle_bg_event(ev);
        }
    }

    fn is_current(&self, track_id: &str) -> bool {
        self.current_track
            .as_ref()
            .map(|t| t.id == track_id)
            .unwrap_or(true)
    }

    /// Shows a newly loaded list; an album's saved list is no longer reachable.
    fn show_tracks(&mut self, tracks: Vec<Track>, view: ActiveView) {
        self.album_back = None;
        self.open_playlist = None;
        self.pending_remove = None;
        self.tracks = tracks;
        self.selected_index = 0;
        self.list_state.select(Some(0));
        self.active_view = view;
    }

    fn handle_bg_event(&mut self, ev: BgEvent) {
        if let Some(job) = ev.finished_job() {
            self.activity.finish(job);
        }
        match ev {
            BgEvent::List(seq, inner) => {
                if seq == self.list_seq {
                    self.handle_bg_event(*inner);
                }
            }
            BgEvent::AudioReady(track, res, lyrics) if self.is_current(&track.id) => match res {
                Ok(audio) => {
                    let hint = audio_hint(&audio, self.language);
                    self.spawn_decode(track, audio.bytes, lyrics, hint);
                }
                Err(e) => {
                    self.activity.finish(crate::activity::Job::Audio);
                    self.current_lyrics = lyrics;
                    self.say(crate::messages::Msg::AudioError(&e));
                }
            },
            BgEvent::AudioReady(..) => {}
            BgEvent::AudioDecoded(track, res, lyrics, hint) => {
                self.on_audio_decoded(track, res, lyrics, hint)
            }
            BgEvent::ArtworkReady(tid, art) if self.is_current(&tid) => {
                self.current_artwork = Some(art)
            }
            BgEvent::ArtworkReady(..) => {}
            BgEvent::TracksReady {
                view,
                kind,
                res: Ok(list),
            } => {
                // An empty library sync keeps whatever is on screen.
                if view == ActiveView::Library && list.is_empty() {
                    self.say(Msg::ListEmpty(kind));
                    return;
                }
                if view == ActiveView::Home {
                    for t in &list {
                        if let Err(e) = self.store.upsert_track(t) {
                            tracing::warn!(error = %e, "cannot save a Home track");
                        }
                    }
                }
                self.say(Msg::ListLoaded {
                    kind,
                    count: list.len(),
                });
                self.show_tracks(list, view);
            }
            BgEvent::TracksReady {
                kind, res: Err(e), ..
            } => self.say(Msg::ListError { kind, err: &e }),
            BgEvent::PlaylistsReady(Ok(playlists)) => {
                self.say(Msg::PlaylistsSynced(playlists.len()));
                self.playlist_state
                    .select(if playlists.is_empty() { None } else { Some(0) });
                self.playlists = playlists;
                // Loaded for the 'm' picker: keep its instructions on screen.
                if let Some(title) = self.picker.as_ref().map(|p| p.track.title.clone()) {
                    self.say(PickerMsg::PickPlaylist(&title));
                    self.select_first_playlist_in_picker();
                }
            }
            BgEvent::PlaylistsReady(Err(e)) => {
                self.picker = None;
                self.say(Msg::PlaylistsError(&e));
            }
            BgEvent::AddedToPlaylist {
                title,
                playlist,
                res: Ok(()),
            } => self.say(PickerMsg::AddedToPlaylist {
                title: &title,
                playlist: &playlist,
            }),
            BgEvent::AddedToPlaylist {
                playlist,
                res: Err(err),
                ..
            } => self.say(PickerMsg::AddToPlaylistError {
                playlist: &playlist,
                err: &err,
            }),
            BgEvent::PlaylistOpened(playlist, Ok(list)) => {
                self.say(Msg::PlaylistOpened {
                    name: &playlist.name,
                    count: list.len(),
                });
                self.show_tracks(list, ActiveView::Library);
                self.open_playlist = Some(playlist);
            }
            BgEvent::PlaylistOpened(playlist, Err(e)) => self.say(Msg::PlaylistError {
                name: &playlist.name,
                err: &e,
            }),
            BgEvent::PlaylistReady(name, Ok(list)) if !list.is_empty() => {
                self.radio = None;
                self.queue.clear();
                for t in &list {
                    self.queue.enqueue_back(t.clone());
                }
                self.show_tracks(list, ActiveView::Library);
                self.say(Msg::PlayingPlaylist {
                    name: &name,
                    count: self.queue.len(),
                });
                self.play_next();
            }
            BgEvent::PlaylistReady(name, _) => self.say(Msg::PlaylistPlayFailed(&name)),
            BgEvent::LoginDone(res) => {
                self.login_in_progress = false;
                match res {
                    Ok(()) => self.say(Msg::LoginOk),
                    Err(e) => self.say(Msg::LoginError(&e)),
                }
            }
            // The album replaces the visible list, which 'o' brings back.
            BgEvent::AlbumOpened(Ok((name, list))) if !list.is_empty() => {
                self.show_album(&name, list)
            }
            BgEvent::AlbumOpened(Ok((name, _))) => self.say(Msg::AlbumEmpty(&name)),
            BgEvent::AlbumOpened(Err(e)) => self.say(Msg::AlbumError(&e)),
            // The new playlist goes first, so the next 'm' offers it without a resync.
            BgEvent::PlaylistCreated { title, name, res } => match res {
                Ok(playlist) => {
                    self.say(PickerMsg::PlaylistCreated {
                        name: &playlist.name,
                        title: &title,
                    });
                    self.playlists.insert(0, playlist);
                }
                Err(err) => self.say(PickerMsg::PlaylistCreateError {
                    name: &name,
                    err: &err,
                }),
            },
            BgEvent::AlbumAddedToLibrary(album, Ok(())) => {
                self.say(Msg::AlbumAddedToLibrary(&album))
            }
            BgEvent::AlbumAddedToLibrary(album, Err(err)) => self.say(Msg::AlbumAddError {
                album: &album,
                err: &err,
            }),
            BgEvent::RemovedFromPlaylist {
                playlist_id,
                playlist,
                song_id,
                title,
                res,
            } => self.on_removed_from_playlist(&playlist_id, &playlist, &song_id, &title, res),
            BgEvent::UpdateInstalled(tag, res) => self.on_update_installed(tag, res),
            BgEvent::NextReady(track, res, lyrics) => self.on_next_ready(track, res, lyrics),
            BgEvent::StationsReady(res) => self.on_stations(res),
            BgEvent::RadioTracks(station, res, play) => self.on_radio_tracks(&station, res, play),
        }
    }
}

#[cfg(test)]
#[path = "../tests/unit/bg_events.rs"]
mod tests;
