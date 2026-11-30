//! Radio. 'R' on a song plays its Apple Music station; Enter on the stations
//! tab (3) plays the chosen one; 'v' plays a vibe (see `vibe.rs`). Each one
//! replaces the queue and keeps it topped up: when 3 songs or fewer are left,
//! the next batch is queued. It stops when the queue is cleared or a whole
//! list is played instead.

use crate::app::{ActiveView, TuiApp};
use crate::bg_events::BgEvent;
use crate::messages::ListKind;
use crate::messages_radio::RadioMsg;
use calyx_core::radio::{Station, song_station_id};
use calyx_core::{StreamingBackend, Track};
use std::collections::HashSet;

/// Songs left in the queue when the next batch is asked for.
const REFILL_AT: usize = 3;
/// Most songs queued at once; the rest of a big batch waits in reserve.
const BATCH: usize = 30;

/// Where a radio's songs come from.
#[derive(Clone)]
pub(crate) enum Source {
    /// An Apple Music station; a song station keeps its seed for the fallback.
    Station {
        id: String,
        seed: Option<Box<Track>>,
    },
    /// A mood, and the next page of editorial playlists to mix for it.
    Vibe { mood: String, page: usize },
}

impl Source {
    /// Tells a batch of this radio from one of a radio started before.
    fn key(&self) -> String {
        match self {
            Source::Station { id, .. } => id.clone(),
            Source::Vibe { mood, .. } => format!("vibe:{mood}"),
        }
    }
}

pub(crate) struct Radio {
    source: Source,
    pub name: String,
    fetching: bool,
    /// Songs already queued by this radio, so none comes twice.
    seen: HashSet<String>,
    /// Fetched songs not queued yet.
    reserve: Vec<Track>,
    /// The last batch brought nothing new: stop asking.
    dry: bool,
    /// The first batch starts playing; not when the seed is already playing.
    play_first: bool,
}

impl TuiApp {
    /// 'R': the station of the selected song (or of the one playing).
    pub fn start_song_radio(&mut self) {
        if self.active_view == ActiveView::Radio {
            self.start_selected_station();
            return;
        }
        let Some(track) = self.selected_track().or_else(|| self.current_track.clone()) else {
            return;
        };
        // The station opens with its seed: when that song is the one playing,
        // the radio follows it instead of starting it over.
        let playing = self
            .current_track
            .as_ref()
            .is_some_and(|c| c.id == track.id);
        let Some(id) = song_station_id(&track.id) else {
            self.say(RadioMsg::NoStation(&track.title));
            return;
        };
        let name = track.title.clone();
        let mut seen = HashSet::new();
        if playing {
            seen.insert(track.id.clone());
        }
        let source = Source::Station {
            id,
            seed: Some(Box::new(track)),
        };
        self.start_radio(source, name, seen, !playing);
    }

    /// Enter on the stations tab.
    pub fn start_selected_station(&mut self) {
        let picked = self.station_state.selected().unwrap_or(0);
        if let Some(Station { id, name }) = self.stations.get(picked).cloned() {
            let source = Source::Station { id, seed: None };
            self.start_radio(source, name, HashSet::new(), true);
        }
    }

    pub(crate) fn start_radio(
        &mut self,
        source: Source,
        name: String,
        seen: HashSet<String>,
        play: bool,
    ) {
        self.queue.clear();
        match source {
            Source::Station { .. } => self.say(RadioMsg::Starting(&name)),
            Source::Vibe { .. } => self.say(RadioMsg::VibeStarting(&name)),
        }
        self.radio = Some(Radio {
            source,
            name,
            fetching: false,
            seen,
            reserve: Vec::new(),
            dry: false,
            play_first: play,
        });
        self.fetch_radio(true);
    }

    fn fetch_radio(&mut self, first: bool) {
        let Some(radio) = self.radio.as_mut() else {
            return;
        };
        radio.fetching = true;
        let (source, key) = (radio.source.clone(), radio.source.key());
        if let Source::Vibe { page, .. } = &mut radio.source {
            *page += 1;
        }
        let backend = self.backend.clone();
        self.spawn_event(async move {
            let res = match &source {
                Source::Station { id, seed } => backend.station_tracks(id, seed.as_deref()).await,
                Source::Vibe { mood, page } => backend.vibe_tracks(mood, *page).await,
            };
            BgEvent::RadioTracks(key, res.map_err(|e| e.to_string()), first)
        });
    }

    /// Takes a batch of the radio still playing; the first one may also
    /// start it.
    pub(crate) fn on_radio_tracks(
        &mut self,
        key: &str,
        res: Result<Vec<Track>, String>,
        first: bool,
    ) {
        let Some(radio) = self.radio.as_mut().filter(|r| r.source.key() == key) else {
            return;
        };
        radio.fetching = false;
        let tracks = match res {
            Ok(tracks) => tracks,
            Err(e) => {
                radio.dry = true;
                self.say(RadioMsg::Error(&e));
                return;
            }
        };
        let fresh: Vec<Track> = tracks
            .into_iter()
            .filter(|t| radio.seen.insert(t.id.clone()))
            .collect();
        radio.dry = fresh.is_empty();
        radio.reserve.extend(fresh);
        let vibe = matches!(radio.source, Source::Vibe { .. });
        let (name, play) = (radio.name.clone(), first && radio.play_first);
        self.queue_from_reserve();
        if !first {
            return;
        }
        match (self.queue.is_empty(), vibe) {
            (true, true) => {
                self.radio = None;
                self.say(RadioMsg::VibeNothing(&name));
            }
            (true, false) => {}
            (false, true) => self.say(RadioMsg::VibePlaying(&name)),
            (false, false) => self.say(RadioMsg::Playing(&name)),
        }
        if play && !self.queue.is_empty() {
            self.play_next();
        }
    }

    /// Moves up to `BATCH` songs from the reserve to the queue.
    fn queue_from_reserve(&mut self) {
        let Some(radio) = self.radio.as_mut() else {
            return;
        };
        let take = radio.reserve.len().min(BATCH);
        for track in radio.reserve.drain(..take) {
            self.queue.enqueue_back(track);
        }
    }

    /// Each loop: tops the queue up when it runs low, from the reserve or
    /// with the next batch.
    pub(crate) fn refill_radio(&mut self) {
        if self.queue.len() > REFILL_AT {
            return;
        }
        let Some(radio) = self.radio.as_ref() else {
            return;
        };
        if !radio.reserve.is_empty() {
            self.queue_from_reserve();
        } else if !radio.fetching && !radio.dry {
            self.fetch_radio(false);
        }
    }

    /// Tab 3: the user's stations.
    pub fn open_stations(&mut self) {
        self.active_view = ActiveView::Radio;
        self.say(RadioMsg::LoadingStations);
        self.activity.start(crate::activity::Job::List);
        let backend = self.backend.clone();
        self.spawn_event(async move {
            BgEvent::StationsReady(backend.fetch_stations().await.map_err(|e| e.to_string()))
        });
    }

    pub(crate) fn on_stations(&mut self, res: Result<Vec<Station>, String>) {
        match res {
            Ok(stations) if stations.is_empty() => self.say(RadioMsg::NoStations),
            Ok(stations) => {
                self.say(crate::messages::Msg::ListLoaded {
                    kind: ListKind::Radio,
                    count: stations.len(),
                });
                self.stations = stations;
                self.station_state.select(Some(0));
            }
            Err(e) => self.say(RadioMsg::StationsError(&e)),
        }
    }
}
