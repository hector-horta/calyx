//! Playback control. How audio is obtained (cache, DRM stream, preview) lives
//! behind the streaming facade; this module only schedules it.

use crate::app::{ActiveView, TuiApp};
use crate::artwork::TerminalCoverArt;
use crate::bg_events::BgEvent;
use crate::messages::Msg;
use calyx_core::{StreamingBackend, Track, TrackEnd};

impl TuiApp {
    pub fn play_track(&mut self, track: Track) {
        if let Some(old) = self.play_task.take() {
            old.abort();
        }
        self.drop_next();
        self.audio.stop();
        let seed = crate::gapless::cover_seed(&track);
        self.current_artwork = Some(TerminalCoverArt::from_jpeg_or_seed(None, &seed));
        self.current_lyrics = vec![calyx_core::LyricLine::new(
            0,
            Msg::SyncingLyrics.text(self.language),
        )];
        self.current_track = Some(track.clone());
        self.say(Msg::LoadingAudio {
            artist: &track.artist,
            title: &track.title,
        });
        self.activity.start(crate::activity::Job::Audio);

        let (backend, tx) = (self.backend.clone(), self.bg_tx.clone());
        self.play_task = Some(tokio::spawn(async move {
            let track = backend.complete_track(track).await;
            let (art_backend, art_tx, art_track) = (backend.clone(), tx.clone(), track.clone());
            tokio::spawn(async move {
                crate::gapless::send_artwork(art_backend, art_tx, &art_track).await
            });
            let (audio, lyrics) =
                tokio::join!(backend.resolve_audio(&track), backend.fetch_lyrics(&track));
            tx.send(BgEvent::AudioReady(
                track,
                audio.map_err(|e| e.to_string()),
                lyrics,
            ))
            .ok();
        }));
    }

    /// Enter: open a playlist, or play the selected track.
    pub fn play_selected(&mut self) {
        if self.active_view == ActiveView::Playlists {
            self.load_selected_playlist(false);
        } else if self.active_view == ActiveView::Radio {
            self.start_selected_station();
        } else if let Some(track) = self.selected_track() {
            self.play_track(track);
        }
    }

    /// Automatic advance (also used to start a freshly queued list).
    pub fn play_next(&mut self) {
        if let Some(next) = self.queue.next_track(self.current_track.clone()) {
            self.play_track(next);
        }
    }

    /// Manual skip ('>'): moves on even when repeating one track.
    pub fn skip_next(&mut self) {
        if let Some(next) = self.queue.skip_track(self.current_track.clone()) {
            self.play_track(next);
        }
    }

    pub fn play_previous(&mut self) {
        if let Some(prev) = self.queue.previous_track(self.current_track.clone()) {
            self.play_track(prev);
        }
    }

    /// Each loop: follows a song ending (gapless join or plain advance) and
    /// queue changes that alter what plays next.
    pub fn check_auto_advance(&mut self) {
        match self.audio.poll_end() {
            TrackEnd::Joined => self.on_joined(),
            TrackEnd::Finished => self.play_next(),
            TrackEnd::Continuing => self.follow_queue(),
        }
        self.refill_radio();
    }

    /// 'p': play the selected playlist, or the visible list from the selection on.
    pub fn play_all(&mut self) {
        if self.active_view == ActiveView::Playlists {
            self.load_selected_playlist(true);
            return;
        }
        if self.tracks.is_empty() {
            return;
        }
        self.radio = None;
        self.queue.clear();
        let start = self.selected_index.min(self.tracks.len() - 1);
        // From the selected track to the end, then wrap around to the start.
        let Some((before, from_selected)) = self.tracks.split_at_checked(start) else {
            return;
        };
        for t in from_selected.iter().chain(before) {
            self.queue.enqueue_back(t.clone());
        }
        self.say(Msg::PlayingList);
        self.play_next();
    }

    /// 'A': enqueue the whole visible track list (an album, a playlist...).
    pub fn enqueue_visible_list(&mut self) {
        if matches!(
            self.active_view,
            ActiveView::Queue | ActiveView::Help | ActiveView::Playlists
        ) || self.tracks.is_empty()
        {
            return;
        }
        for t in &self.tracks {
            self.queue.enqueue_back(t.clone());
        }
        self.say(Msg::ListEnqueued(self.tracks.len()));
    }
}
