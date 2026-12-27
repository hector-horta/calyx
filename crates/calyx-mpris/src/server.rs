//! Async D-Bus session lifecycle and non-blocking updates for `MprisControls`.

use crate::desktop::DesktopInstaller;
use crate::interfaces::{MprisPlayer, MprisRoot, PlayerSnapshot};
use crate::types::{MediaEvent, position_jumped};
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, RwLock};
use std::time::Instant;
use tokio::sync::mpsc::{UnboundedSender, unbounded_channel};
use zbus::connection::Builder;

const OBJECT_PATH: &str = "/org/mpris/MediaPlayer2";
const BUS_PREFIX: &str = "org.mpris.MediaPlayer2.calyx";

enum UpdateKind {
    Metadata,
    Playback,
    /// The position left the timeline clients extrapolate (µs).
    Seeked(i64),
}

/// The playback state last sent, to tell a seek from time passing.
struct Sent {
    playing: bool,
    position_us: i64,
    at: Instant,
}

pub struct MprisControls {
    state: Arc<RwLock<PlayerSnapshot>>,
    updates: UnboundedSender<UpdateKind>,
    events: Receiver<MediaEvent>,
    /// `None` until the first playback update of each song.
    last: Option<Sent>,
}

impl MprisControls {
    /// Registers Calyx on the D-Bus session bus (and then installs the
    /// desktop entry); `None` when there is no session bus (e.g. over SSH).
    pub fn start() -> Option<Self> {
        let x11_address = if has_standard_session_bus() {
            None
        } else if let Some(address) = x11_session_bus_address() {
            Some(address)
        } else {
            tracing::debug!("no D-Bus session bus: no MPRIS player");
            return None;
        };
        let state = Arc::new(RwLock::new(PlayerSnapshot {
            status: "Stopped",
            ..PlayerSnapshot::default()
        }));
        let (ev_tx, events) = channel();
        let (upd_tx, mut upd_rx) = unbounded_channel();

        let task_state = Arc::clone(&state);
        tokio::spawn(async move {
            let address = x11_address.as_deref();
            let conn = match build_connection(Arc::clone(&task_state), ev_tx, address).await {
                Ok(c) => {
                    tracing::info!("MPRIS D-Bus registered");
                    DesktopInstaller::register();
                    c
                }
                Err(e) => {
                    tracing::warn!(error = %e, "MPRIS D-Bus unavailable");
                    return;
                }
            };

            while let Some(kind) = upd_rx.recv().await {
                let Ok(iface_ref) = conn
                    .object_server()
                    .interface::<_, MprisPlayer>(OBJECT_PATH)
                    .await
                else {
                    continue;
                };
                let iface = iface_ref.get().await;
                let ctxt = iface_ref.signal_emitter();
                match kind {
                    UpdateKind::Metadata => {
                        drop(iface.metadata_changed(ctxt).await);
                    }
                    UpdateKind::Playback => {
                        drop(iface.playback_status_changed(ctxt).await);
                    }
                    UpdateKind::Seeked(position_us) => {
                        drop(MprisPlayer::seeked(ctxt, position_us).await);
                    }
                }
            }
        });

        Some(Self {
            state,
            updates: upd_tx,
            events,
            last: None,
        })
    }

    pub fn set_metadata(
        &mut self,
        track_id: &str,
        title: &str,
        artist: &str,
        album: &str,
        cover_url: Option<&str>,
        duration_ms: u64,
    ) {
        if let Ok(mut guard) = self.state.write() {
            guard.track_id = track_id.to_string();
            guard.title = title.to_string();
            guard.artist = artist.to_string();
            guard.album = album.to_string();
            guard.cover_url = cover_url.map(str::to_string);
            guard.duration_us = i64::try_from(duration_ms.saturating_mul(1000)).unwrap_or(i64::MAX);
        }
        // Clients re-read the position with a new song: no seek to report.
        self.last = None;
        drop(self.updates.send(UpdateKind::Metadata));
    }

    /// Updates the status and position. Signals the status only when it
    /// changes and `Seeked` when the position jumps; time passing is not
    /// signalled, since clients extrapolate it.
    pub fn set_playback(&mut self, playing: bool, position_ms: u64) {
        let position_us = i64::try_from(position_ms.saturating_mul(1000)).unwrap_or(i64::MAX);
        let jumped = self.last.as_ref().is_some_and(|l| {
            let elapsed_us = i64::try_from(l.at.elapsed().as_micros()).unwrap_or(i64::MAX);
            position_jumped(l.position_us, l.playing, elapsed_us, position_us)
        });
        let status_changed = self.last.as_ref().is_none_or(|l| l.playing != playing);

        if let Ok(mut guard) = self.state.write() {
            guard.status = if playing { "Playing" } else { "Paused" };
            guard.position_us = position_us;
        }

        if status_changed {
            drop(self.updates.send(UpdateKind::Playback));
        }
        if jumped {
            drop(self.updates.send(UpdateKind::Seeked(position_us)));
        }

        self.last = Some(Sent {
            playing,
            position_us,
            at: Instant::now(),
        });
    }

    pub fn next_event(&self) -> Option<MediaEvent> {
        self.events.try_recv().ok()
    }
}

fn x11_session_bus_address() -> Option<String> {
    let display = std::env::var("DISPLAY").ok()?;
    let disp_num = display.strip_prefix(':')?.split('.').next()?;
    let machine_id = std::fs::read_to_string("/etc/machine-id").ok()?;
    let home = dirs::home_dir()?;
    let file = home
        .join(".dbus")
        .join("session-bus")
        .join(format!("{}-{disp_num}", machine_id.trim()));
    let content = std::fs::read_to_string(file).ok()?;
    for line in content.lines() {
        if let Some(rest) = line.trim().strip_prefix("DBUS_SESSION_BUS_ADDRESS=") {
            return Some(rest.trim_matches('\'').trim_matches('"').to_string());
        }
    }
    None
}

fn has_standard_session_bus() -> bool {
    crate::bus::has_session_bus(
        std::env::var_os("DBUS_SESSION_BUS_ADDRESS"),
        std::env::var_os("XDG_RUNTIME_DIR").map(std::path::PathBuf::from),
    )
}

/// The session bus, or the X11 `dbus-launch` one at `x11_address`.
fn session_builder(x11_address: Option<&str>) -> zbus::Result<Builder<'static>> {
    match x11_address {
        Some(address) => Builder::address(address),
        None => Builder::session(),
    }
}

async fn build_connection(
    state: Arc<RwLock<PlayerSnapshot>>,
    events: std::sync::mpsc::Sender<MediaEvent>,
    x11_address: Option<&str>,
) -> zbus::Result<zbus::Connection> {
    let primary = session_builder(x11_address)?
        .name(BUS_PREFIX)?
        .serve_at(OBJECT_PATH, MprisRoot)?
        .serve_at(
            OBJECT_PATH,
            MprisPlayer {
                state: Arc::clone(&state),
                events: events.clone(),
            },
        )?
        .build()
        .await;
    if primary.is_ok() {
        return primary;
    }
    let fallback = format!("{BUS_PREFIX}.instance{}", std::process::id());
    session_builder(x11_address)?
        .name(fallback)?
        .serve_at(OBJECT_PATH, MprisRoot)?
        .serve_at(OBJECT_PATH, MprisPlayer { state, events })?
        .build()
        .await
}
