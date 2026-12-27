//! Keeps the OS media controls and `now_playing.json` in step with the
//! player (what ListeningTo reads), and turns media keys into player actions.

use crate::app::TuiApp;
use crate::os_media::{MediaControlEvent, MediaPosition, SeekDirection};
use calyx_core::PlaybackStatus;
use calyx_core::now_playing::{self, NowPlaying, PlayState, REFRESH_EVERY, SCHEMA};
use std::path::PathBuf;
use std::time::{Duration, Instant};

/// How often the OS gets the position while playing (MPRIS readers poll it).
const POSITION_EVERY: Duration = Duration::from_secs(1);

/// What was last published: (track id, play state).
type Shown = (String, PlayState);

/// What a sync has to do.
#[derive(Debug, Default, PartialEq)]
struct Due {
    new_song: bool,
    os: bool,
    file: bool,
    clear: bool,
}

/// Determines what needs to be updated in the now-playing state.
fn due(
    shown: Option<&Shown>,
    next: Option<&Shown>,
    os_at: Option<Instant>,
    file_at: Option<Instant>,
) -> Due {
    match next {
        None => Due {
            clear: shown.is_some(),
            ..Due::default()
        },
        Some(k) => {
            let changed = shown != Some(k);
            let new_song = shown.is_none_or(|s| s.0 != k.0);
            // Never published (or a seek reset it): publish now, paused too.
            let os = changed
                || os_at.is_none()
                || (k.1 == PlayState::Playing
                    && os_at.is_some_and(|t| t.elapsed() >= POSITION_EVERY));
            let file = changed || file_at.is_none_or(|t| t.elapsed() >= REFRESH_EVERY);
            Due {
                new_song,
                os,
                file,
                clear: false,
            }
        }
    }
}

/// Off by default (`--no-now-playing`); `start` turns it on.
#[derive(Default)]
pub struct Publisher {
    /// Registered with the OS only while a song is loaded, so the media
    /// overlay shows no empty calyx card before the first song.
    os: Option<crate::os_media::OsMedia>,
    /// Whether to register; turned off when the OS has no media service.
    os_wanted: bool,
    file: Option<PathBuf>,
    shown: Option<Shown>,
    os_at: Option<Instant>,
    file_at: Option<Instant>,
}

impl Publisher {
    /// On: the OS media controls when the OS has them, and the JSON file.
    pub fn start() -> Self {
        Self {
            os: None,
            os_wanted: true,
            file: Some(now_playing::now_playing_file()),
            shown: None,
            os_at: None,
            file_at: None,
        }
    }

    /// The position jumped (a seek): publish it on the next sync instead of
    /// waiting for the usual schedule.
    pub fn position_jumped(&mut self) {
        self.os_at = None;
        self.file_at = None;
    }

    /// The next media key pressed, if the OS controls are on.
    pub fn next_event(&self) -> Option<MediaControlEvent> {
        self.os.as_ref()?.next_event()
    }

    /// Publishes the new track state to OS controls and JSON file based on synchronization requirements.
    pub fn publish(&mut self, next: Option<(String, NowPlaying)>) {
        let key = next.as_ref().map(|(id, np)| (id.clone(), np.state));
        let due = due(self.shown.as_ref(), key.as_ref(), self.os_at, self.file_at);

        if due.clear {
            // Dropping the controls removes calyx's card from the overlay.
            self.os = None;
            if let Some(path) = &self.file {
                now_playing::clear(path);
            }
            self.shown = None;
            return;
        }

        let Some((_, np)) = next else {
            return;
        };

        if due.os {
            if self.os.is_none() && self.os_wanted {
                self.os = crate::os_media::OsMedia::start();
                self.os_wanted = self.os.is_some();
            }
            if let Some(os) = self.os.as_mut() {
                os.show(&np, due.new_song);
            }
            self.os_at = Some(Instant::now());
        }

        if due.file {
            if let Some(path) = &self.file
                && let Err(e) = np.write_to(path)
            {
                tracing::debug!(error = %e, "could not write now_playing.json");
            }
            self.file_at = Some(Instant::now());
        }

        self.shown = key;
    }
}

impl Drop for Publisher {
    fn drop(&mut self) {
        if let (Some(path), Some(_)) = (&self.file, &self.shown) {
            now_playing::clear(path);
        }
    }
}

impl TuiApp {
    /// What to publish: outer `None` keeps the last state (the next song is
    /// loading, so the OS does not flicker to "stopped" between songs);
    /// `Some(None)` means nothing is playing; otherwise (track id, snapshot).
    fn now_playing_snapshot(&self) -> Option<Option<(String, NowPlaying)>> {
        let state = match self.playback_status() {
            PlaybackStatus::Playing => PlayState::Playing,
            PlaybackStatus::Paused => PlayState::Paused,
            _ => {
                return if self.activity.busy(&[crate::activity::Job::Audio]) {
                    None
                } else {
                    Some(None)
                };
            }
        };

        let Some(track) = self.current_track.as_ref() else {
            return Some(None);
        };
        let (elapsed, total) = self.playback_progress();
        let duration_ms = total.as_millis() as u64;
        let position_ms = (elapsed.as_millis() as u64).min(duration_ms);

        Some(Some((
            track.id.clone(),
            NowPlaying {
                schema: SCHEMA,
                player: "calyx",
                state,
                title: track.title.clone(),
                artist: track.artist.clone(),
                album: track.album.clone(),
                artwork_url: track.artwork_url.clone(),
                duration_ms,
                position_ms,
                updated_at_ms: now_playing::now_ms(),
            },
        )))
    }

    /// Publishes the current song (called on every turn of the event loop;
    /// the publisher only does work when something is due).
    pub fn sync_now_playing(&mut self) {
        if let Some(next) = self.now_playing_snapshot() {
            self.now_playing.publish(next);
        }
    }

    /// Applies the media keys pressed since the last turn: play/pause, next,
    /// previous, stop, seek and "go to position".
    pub fn handle_media_keys(&mut self) {
        while let Some(event) = self.now_playing.next_event() {
            let status = self.playback_status();
            match event {
                MediaControlEvent::Play if status == PlaybackStatus::Paused => self.toggle_pause(),
                MediaControlEvent::Pause if status == PlaybackStatus::Playing => {
                    self.toggle_pause()
                }
                MediaControlEvent::Toggle => self.toggle_pause(),
                MediaControlEvent::Next => self.skip_next(),
                MediaControlEvent::Previous => self.play_previous(),
                MediaControlEvent::Stop => self.audio.stop(),
                MediaControlEvent::Seek(dir) => {
                    self.seek_by(crate::seek::SEEK_STEP, dir == SeekDirection::Backward)
                }
                MediaControlEvent::SeekBy(dir, step) => {
                    self.seek_by(step, dir == SeekDirection::Backward)
                }
                MediaControlEvent::SetPosition(MediaPosition(to)) => self.seek_to(to),
                _ => {}
            }
        }
    }
}

#[cfg(test)]
#[path = "../tests/unit/now_playing_sync.rs"]
mod tests;
