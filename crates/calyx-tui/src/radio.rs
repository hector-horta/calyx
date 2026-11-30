//! Radio. 'R' on a song plays its Apple Music station; Enter on the stations
//! tab (3) plays the chosen one. A station replaces the queue and keeps it
//! topped up: when 3 songs or fewer are left, the next batch is queued. It
//! stops when the queue is cleared or a whole list is played instead.

use crate::app::{ActiveView, TuiApp};
use crate::bg_events::BgEvent;
use crate::messages::ListKind;
use crate::messages_radio::RadioMsg;
use calyx_core::radio::{Station, song_station_id};
use calyx_core::{StreamingBackend, Track};
use std::collections::HashSet;

/// Songs left in the queue when the next batch is asked for.
const REFILL_AT: usize = 3;

pub(crate) struct Radio {
    station: String,
    pub name: String,
    /// The song a song station started from (for the fallback).
    seed: Option<Track>,
    fetching: bool,
    /// Songs already queued by this station, so none comes twice.
    seen: HashSet<String>,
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
        match song_station_id(&track.id) {
            Some(station) => self.start_radio(station, track.title.clone(), Some(track), !playing),
            None => self.say(RadioMsg::NoStation(&track.title)),
        }
    }

    /// Enter on the stations tab.
    pub fn start_selected_station(&mut self) {
        let picked = self.station_state.selected().unwrap_or(0);
        if let Some(Station { id, name }) = self.stations.get(picked).cloned() {
            self.start_radio(id, name, None, true);
        }
    }

    fn start_radio(&mut self, station: String, name: String, seed: Option<Track>, play: bool) {
        self.queue.clear();
        self.say(RadioMsg::Starting(&name));
        let mut seen = HashSet::new();
        if !play && let Some(seed) = &seed {
            seen.insert(seed.id.clone());
        }
        self.radio = Some(Radio {
            station,
            name,
            seed,
            fetching: false,
            seen,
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
        let (station, seed) = (radio.station.clone(), radio.seed.clone());
        let backend = self.backend.clone();
        self.spawn_event(async move {
            let res = backend.station_tracks(&station, seed.as_ref()).await;
            BgEvent::RadioTracks(station, res.map_err(|e| e.to_string()), first)
        });
    }

    /// Queues a batch of the station still playing; the first one may also
    /// start it.
    pub(crate) fn on_radio_tracks(
        &mut self,
        station: &str,
        res: Result<Vec<Track>, String>,
        first: bool,
    ) {
        let Some(radio) = self.radio.as_mut().filter(|r| r.station == station) else {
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
        let (name, play) = (radio.name.clone(), first && radio.play_first);
        for track in fresh {
            self.queue.enqueue_back(track);
        }
        if first && !self.queue.is_empty() {
            self.say(RadioMsg::Playing(&name));
            if play {
                self.play_next();
            }
        }
    }

    /// Each loop: asks for the next batch when the station's queue runs low.
    pub(crate) fn refill_radio(&mut self) {
        let low = self.queue.len() <= REFILL_AT;
        if self
            .radio
            .as_ref()
            .is_some_and(|r| low && !r.fetching && !r.dry)
        {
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
