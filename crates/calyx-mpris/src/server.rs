//! Async D-Bus session lifecycle and non-blocking updates for `MprisControls`.

use crate::desktop::DesktopInstaller;
use crate::interfaces::{MprisPlayer, MprisRoot, PlayerSnapshot};
use crate::types::MediaEvent;
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, RwLock};
use tokio::sync::mpsc::{UnboundedSender, unbounded_channel};
use zbus::connection::Builder;

const OBJECT_PATH: &str = "/org/mpris/MediaPlayer2";
const BUS_PREFIX: &str = "org.mpris.MediaPlayer2.calyx";

enum UpdateKind {
    Metadata,
    Playback,
}

pub struct MprisControls {
    state: Arc<RwLock<PlayerSnapshot>>,
    updates: UnboundedSender<UpdateKind>,
    events: Receiver<MediaEvent>,
}

impl MprisControls {
    /// Registers Calyx on the D-Bus session bus and installs the desktop entry.
    pub fn start() -> Option<Self> {
        DesktopInstaller::register();
        let state = Arc::new(RwLock::new(PlayerSnapshot {
            status: "Stopped",
            ..PlayerSnapshot::default()
        }));
        let (ev_tx, events) = channel();
        let (upd_tx, mut upd_rx) = unbounded_channel();

        let task_state = Arc::clone(&state);
        tokio::spawn(async move {
            let conn = match build_connection(Arc::clone(&task_state), ev_tx).await {
                Ok(c) => {
                    tracing::info!("MPRIS D-Bus registered");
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
                }
            }
        });

        Some(Self {
            state,
            updates: upd_tx,
            events,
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
        drop(self.updates.send(UpdateKind::Metadata));
    }

    pub fn set_playback(&mut self, playing: bool, position_ms: u64) {
        if let Ok(mut guard) = self.state.write() {
            guard.status = if playing { "Playing" } else { "Paused" };
            guard.position_us = i64::try_from(position_ms.saturating_mul(1000)).unwrap_or(i64::MAX);
        }
        drop(self.updates.send(UpdateKind::Playback));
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
    std::env::var_os("DBUS_SESSION_BUS_ADDRESS").is_some_and(|v| !v.is_empty())
        || std::env::var_os("XDG_RUNTIME_DIR")
            .is_some_and(|dir| std::path::Path::new(&dir).join("bus").exists())
}

fn session_builder() -> zbus::Result<Builder<'static>> {
    if !has_standard_session_bus()
        && let Some(addr) = x11_session_bus_address()
    {
        return Builder::address(addr.as_str());
    }
    Builder::session()
}

async fn build_connection(
    state: Arc<RwLock<PlayerSnapshot>>,
    events: std::sync::mpsc::Sender<MediaEvent>,
) -> zbus::Result<zbus::Connection> {
    let primary = session_builder()?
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
    session_builder()?
        .name(fallback)?
        .serve_at(OBJECT_PATH, MprisRoot)?
        .serve_at(OBJECT_PATH, MprisPlayer { state, events })?
        .build()
        .await
}
