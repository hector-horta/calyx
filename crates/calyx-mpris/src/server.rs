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
                Ok(c) => c,
                Err(e) => {
                    tracing::debug!(error = %e, "MPRIS D-Bus unavailable");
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
                        let _ = iface.metadata_changed(ctxt).await;
                    }
                    UpdateKind::Playback => {
                        let _ = iface.playback_status_changed(ctxt).await;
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
        let _ = self.updates.send(UpdateKind::Metadata);
    }

    pub fn set_playback(&mut self, playing: bool, position_ms: u64) {
        if let Ok(mut guard) = self.state.write() {
            guard.status = if playing { "Playing" } else { "Paused" };
            guard.position_us = i64::try_from(position_ms.saturating_mul(1000)).unwrap_or(i64::MAX);
        }
        let _ = self.updates.send(UpdateKind::Playback);
    }

    pub fn next_event(&self) -> Option<MediaEvent> {
        self.events.try_recv().ok()
    }
}

async fn build_connection(
    state: Arc<RwLock<PlayerSnapshot>>,
    events: std::sync::mpsc::Sender<MediaEvent>,
) -> zbus::Result<zbus::Connection> {
    let primary = Builder::session()?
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
    Builder::session()?
        .name(fallback)?
        .serve_at(OBJECT_PATH, MprisRoot)?
        .serve_at(OBJECT_PATH, MprisPlayer { state, events })?
        .build()
        .await
}
