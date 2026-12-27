//! The OS media controls: Windows SMTC, Linux MPRIS (D-Bus) and macOS Now
//! Playing, through `souvlaki`. Apps such as ListeningTo read what calyx
//! plays from there, and the media keys come back as events. Optional: with
//! no media service (SSH without a session bus) it is simply off.

use calyx_core::now_playing::{NowPlaying, PlayState};
#[cfg(target_os = "linux")]
pub use calyx_mpris::{MediaEvent as MediaControlEvent, MediaPosition, SeekDir as SeekDirection};
#[cfg(not(target_os = "linux"))]
pub use souvlaki::{MediaControlEvent, MediaPosition, SeekDirection};
#[cfg(not(target_os = "linux"))]
use souvlaki::{MediaControls, MediaMetadata, MediaPlayback, PlatformConfig};
use std::ffi::OsString;
use std::path::PathBuf;
#[cfg(not(target_os = "linux"))]
use std::sync::mpsc::{Receiver, channel};
#[cfg(not(target_os = "linux"))]
use std::time::Duration;

/// Whether a D-Bus session bus is there to connect to: its address is set,
/// or its socket exists in the runtime dir (what zbus falls back to).
/// souvlaki only connects later, on a thread that panics when it cannot.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub fn has_session_bus(address: Option<OsString>, runtime_dir: Option<PathBuf>) -> bool {
    address.is_some_and(|a| !a.is_empty())
        || runtime_dir.is_some_and(|dir| dir.join("bus").exists())
}

#[cfg(target_os = "linux")]
pub struct OsMedia {
    controls: calyx_mpris::MprisControls,
}

#[cfg(target_os = "linux")]
impl OsMedia {
    /// Registers calyx with Linux MPRIS over D-Bus; `None` without a session bus.
    pub fn start() -> Option<Self> {
        if !has_session_bus(
            std::env::var_os("DBUS_SESSION_BUS_ADDRESS"),
            std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from),
        ) {
            tracing::debug!("no D-Bus session bus: no OS media controls");
            return None;
        }
        Some(Self {
            controls: calyx_mpris::MprisControls::start()?,
        })
    }

    pub fn show(&mut self, np: &NowPlaying, new_song: bool) {
        if new_song {
            self.controls.set_metadata(
                &np.track_id,
                &np.title,
                &np.artist,
                &np.album,
                np.artwork_url.as_deref(),
                np.duration_ms,
            );
        }
        self.controls
            .set_playback(np.state == PlayState::Playing, np.position_ms);
    }

    pub fn next_event(&self) -> Option<MediaControlEvent> {
        self.controls.next_event()
    }
}

#[cfg(not(target_os = "linux"))]
pub struct OsMedia {
    controls: MediaControls,
    events: Receiver<MediaControlEvent>,
    /// Kept alive (and pumped) for as long as the controls exist.
    #[cfg(windows)]
    window: crate::os_media_window::HiddenWindow,
}

#[cfg(not(target_os = "linux"))]
impl OsMedia {
    /// Registers calyx with the OS media controls; `None` when the OS has
    /// none to offer (it is logged at debug level, never shown as an error).
    pub fn start() -> Option<Self> {
        // Over SSH there is usually no session bus: MPRIS stays off.
        #[cfg(target_os = "linux")]
        if !has_session_bus(
            std::env::var_os("DBUS_SESSION_BUS_ADDRESS"),
            std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from),
        ) {
            tracing::debug!("no D-Bus session bus: no OS media controls");
            return None;
        }
        // The overlay names the session after this identity ("Calyx").
        #[cfg(windows)]
        crate::os_media_identity::register();
        // macOS only lists apps with an AppKit event loop in Now Playing.
        #[cfg(target_os = "macos")]
        crate::os_media_macos::start();
        #[cfg(windows)]
        let window = crate::os_media_window::HiddenWindow::create()?;
        #[cfg(windows)]
        let hwnd = Some(window.handle());
        #[cfg(not(windows))]
        let hwnd = None;

        let config = PlatformConfig {
            display_name: "calyx",
            dbus_name: "calyx",
            hwnd,
        };

        let mut controls = match MediaControls::new(config) {
            Ok(c) => c,
            Err(e) => {
                tracing::debug!(error = ?e, "no OS media controls");
                return None;
            }
        };

        let (tx, events) = channel();
        // A closed receiver (calyx exiting) just drops the key press.
        let forward = move |event| drop(tx.send(event));
        if let Err(e) = controls.attach(forward) {
            tracing::debug!(error = ?e, "media keys unavailable");
            return None;
        }

        Some(Self {
            controls,
            events,
            #[cfg(windows)]
            window,
        })
    }

    /// Updates the OS media controls with the current playback state and metadata.
    pub fn show(&mut self, np: &NowPlaying, new_song: bool) {
        if new_song {
            let metadata = MediaMetadata {
                title: Some(&np.title),
                artist: Some(&np.artist),
                album: Some(&np.album),
                cover_url: np.artwork_url.as_deref(),
                duration: Some(Duration::from_millis(np.duration_ms)),
            };
            if let Err(e) = self.controls.set_metadata(metadata) {
                tracing::debug!(error = ?e, "failed to set metadata");
            }
        }

        let progress = Some(MediaPosition(Duration::from_millis(np.position_ms)));
        let playback = match np.state {
            PlayState::Playing => MediaPlayback::Playing { progress },
            PlayState::Paused => MediaPlayback::Paused { progress },
        };
        if let Err(e) = self.controls.set_playback(playback) {
            tracing::debug!(error = ?e, "failed to set playback state");
        }
    }

    /// The next media key pressed, if any. First pumps what the OS talks to:
    /// the hidden window on Windows, the AppKit event queue on macOS.
    pub fn next_event(&self) -> Option<MediaControlEvent> {
        #[cfg(windows)]
        self.window.pump();
        #[cfg(target_os = "macos")]
        crate::os_media_macos::pump();
        self.events.try_recv().ok()
    }
}

#[cfg(test)]
#[path = "../tests/unit/os_media.rs"]
mod tests;
