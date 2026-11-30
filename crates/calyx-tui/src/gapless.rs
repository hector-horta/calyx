//! Gapless playback. While a song plays, the one the queue will play next is
//! resolved and decoded in the background and queued in the audio engine
//! right behind it (`NativeAudioEngine::stage_next`), so it starts the moment
//! the current one ends. A queue change that alters what comes next calls
//! the staged song off before it starts.

use crate::app::{Backend, TuiApp};
use crate::artwork::TerminalCoverArt;
use crate::bg_events::BgEvent;
use calyx_core::{DecodedTrack, LyricLine, StreamingBackend, Track, decode_track};
use std::sync::Arc;

/// The next song as it gets ready, and its decoded audio with its hint.
pub(crate) type NextAudio = Result<(DecodedTrack, String), String>;

#[derive(Default)]
pub(crate) struct Gapless {
    /// The song planned to come next, and the queue version it was checked at.
    planned: Option<(String, u64)>,
    task: Option<tokio::task::JoinHandle<()>>,
    /// Its lyrics and audio hint, once it is queued in the engine.
    staged: Option<(Track, Vec<LyricLine>, String)>,
}

/// The seed of a song's placeholder cover (the same one while it loads).
pub(crate) fn cover_seed(track: &Track) -> String {
    format!(
        "{}:{}:{}:{}",
        track.id, track.artist, track.album, track.title
    )
}

/// Fetches the cover of `track` and reports it with `BgEvent::ArtworkReady`.
pub(crate) async fn send_artwork(
    backend: Arc<Backend>,
    tx: tokio::sync::mpsc::UnboundedSender<BgEvent>,
    track: &Track,
) {
    let Some(url) = track.artwork_url.as_deref() else {
        return;
    };
    if let Ok(bytes) = backend.fetch_artwork(url).await {
        let art = TerminalCoverArt::from_jpeg_or_seed(Some(&bytes), &cover_seed(track));
        // The receiver is only gone once calyx is exiting.
        tx.send(BgEvent::ArtworkReady(track.id.clone(), art)).ok();
    }
}

impl TuiApp {
    /// Plans the song that follows the current one and prepares it in the
    /// background: resolved (cache, full stream or preview), lyrics, decoded.
    pub(crate) fn prepare_next(&mut self) {
        self.drop_next();
        let Some(next) = self.queue.plan_next(self.current_track.as_ref()) else {
            return;
        };
        self.gapless.planned = Some((next.id.clone(), self.queue.version()));
        self.caching = Some((next.id.clone(), std::time::Instant::now()));
        let (backend, tx, lang) = (self.backend.clone(), self.bg_tx.clone(), self.language);
        self.gapless.task = Some(tokio::spawn(async move {
            let track = backend.complete_track(next).await;
            let (audio, lyrics) =
                tokio::join!(backend.resolve_audio(&track), backend.fetch_lyrics(&track));
            let res = match audio {
                Ok(audio) => {
                    let hint = crate::bg_events::audio_hint(&audio, lang);
                    let decode = move || decode_track(audio.bytes).map_err(|e| e.to_string());
                    match tokio::task::spawn_blocking(decode).await {
                        Ok(decoded) => decoded.map(|d| (d, hint)),
                        Err(e) => Err(e.to_string()),
                    }
                }
                Err(e) => Err(e.to_string()),
            };
            tx.send(BgEvent::NextReady(track, res, lyrics)).ok();
        }));
    }

    /// Queues the prepared song in the engine, if it is still the one planned.
    pub(crate) fn on_next_ready(&mut self, track: Track, res: NextAudio, lyrics: Vec<LyricLine>) {
        if self
            .gapless
            .planned
            .as_ref()
            .is_none_or(|(id, _)| *id != track.id)
        {
            return;
        }
        self.gapless.task = None;
        if self.caching.as_ref().is_some_and(|(id, _)| *id == track.id) {
            self.caching = None;
        }
        match res {
            Ok((decoded, hint)) => {
                if self.audio.stage_next(decoded) {
                    self.gapless.staged = Some((track, lyrics, hint));
                }
            }
            // The normal advance tries again when the current song ends.
            Err(e) => tracing::debug!(error = %e, id = %track.id, "next song not staged"),
        }
    }

    /// After a queue change: keeps the planned song if it still comes next,
    /// otherwise calls it off and plans again.
    pub(crate) fn follow_queue(&mut self) {
        let Some((id, version)) = self.gapless.planned.clone() else {
            return;
        };
        if version == self.queue.version() {
            return;
        }
        let next = self.queue.plan_next(self.current_track.as_ref());
        if next.is_some_and(|t| t.id == id) {
            self.gapless.planned = Some((id, self.queue.version()));
        } else {
            self.prepare_next();
        }
    }

    /// Drops what was planned for the next song. A staged song that has
    /// already started is kept: the engine reports the join next.
    pub(crate) fn drop_next(&mut self) {
        if let Some(task) = self.gapless.task.take() {
            task.abort();
        }
        if let Some((id, _)) = self.gapless.planned.take()
            && self.caching.as_ref().is_some_and(|(c, _)| *c == id)
        {
            self.caching = None;
        }
        if self.gapless.staged.is_some() && self.audio.unstage() {
            self.gapless.staged = None;
        }
    }

    /// The staged song took over without a gap: it becomes the current one.
    pub(crate) fn on_joined(&mut self) {
        let Some((track, lyrics, hint)) = self.gapless.staged.take() else {
            // Nothing known was staged: restart cleanly with the queue's next.
            self.play_next();
            return;
        };
        let advanced = self.queue.next_track(self.current_track.clone());
        if advanced.as_ref().is_none_or(|t| t.id != track.id) {
            tracing::warn!(id = %track.id, "the queue moved on to another song than the staged one");
        }
        self.current_artwork = Some(TerminalCoverArt::from_jpeg_or_seed(
            None,
            &cover_seed(&track),
        ));
        let (backend, tx, art_track) = (self.backend.clone(), self.bg_tx.clone(), track.clone());
        tokio::spawn(async move { send_artwork(backend, tx, &art_track).await });
        self.current_lyrics = lyrics;
        self.audio_hint = hint;
        self.current_track = Some(track);
        self.prepare_next();
    }
}
