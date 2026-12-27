//! MPRIS2 D-Bus interfaces (`org.mpris.MediaPlayer2` and `.Player`).

use crate::types::{MediaEvent, MediaPosition, SeekDir, sanitize_track_id};
use std::collections::HashMap;
use std::sync::mpsc::Sender;
use std::sync::{Arc, RwLock};
use std::time::Duration;
use zbus::object_server::SignalEmitter;
use zbus::zvariant::{ObjectPath, OwnedValue, Value};

#[derive(Debug, Clone, Default)]
pub struct PlayerSnapshot {
    pub track_id: String,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub cover_url: Option<String>,
    pub duration_us: i64,
    pub position_us: i64,
    pub status: &'static str,
}

impl PlayerSnapshot {
    pub fn track_object_path(&self) -> String {
        format!("/org/calyx/track/{}", sanitize_track_id(&self.track_id))
    }
}

pub struct MprisRoot;

#[zbus::interface(name = "org.mpris.MediaPlayer2")]
impl MprisRoot {
    #[zbus(property)]
    async fn can_quit(&self) -> bool {
        false
    }

    #[zbus(property)]
    async fn can_raise(&self) -> bool {
        false
    }

    #[zbus(property)]
    async fn has_track_list(&self) -> bool {
        false
    }

    #[zbus(property)]
    async fn identity(&self) -> &str {
        "Calyx"
    }

    #[zbus(property)]
    async fn desktop_entry(&self) -> &str {
        "calyx"
    }

    #[zbus(property)]
    async fn supported_uri_schemes(&self) -> Vec<String> {
        Vec::new()
    }

    #[zbus(property)]
    async fn supported_mime_types(&self) -> Vec<String> {
        Vec::new()
    }
}

pub struct MprisPlayer {
    pub state: Arc<RwLock<PlayerSnapshot>>,
    pub events: Sender<MediaEvent>,
}

impl MprisPlayer {
    fn emit(&self, ev: MediaEvent) {
        let _ = self.events.send(ev);
    }
}

#[zbus::interface(name = "org.mpris.MediaPlayer2.Player")]
impl MprisPlayer {
    async fn next(&self) {
        self.emit(MediaEvent::Next);
    }

    async fn previous(&self) {
        self.emit(MediaEvent::Previous);
    }

    async fn pause(&self) {
        self.emit(MediaEvent::Pause);
    }

    async fn play_pause(&self) {
        self.emit(MediaEvent::Toggle);
    }

    async fn stop(&self) {
        self.emit(MediaEvent::Stop);
    }

    async fn play(&self) {
        self.emit(MediaEvent::Play);
    }

    async fn seek(&self, offset: i64) {
        let dir = if offset < 0 {
            SeekDir::Backward
        } else {
            SeekDir::Forward
        };
        let step = Duration::from_micros(offset.unsigned_abs());
        self.emit(MediaEvent::SeekBy(dir, step));
    }

    async fn set_position(
        &self,
        #[zbus(signal_emitter)] ctxt: SignalEmitter<'_>,
        track_id: ObjectPath<'_>,
        position: i64,
    ) {
        let current_path = self
            .state
            .read()
            .map(|s| s.track_object_path())
            .unwrap_or_default();
        if track_id.as_str() == current_path && position >= 0 {
            self.emit(MediaEvent::SetPosition(MediaPosition(
                Duration::from_micros(position as u64),
            )));
            let _ = Self::seeked(&ctxt, position).await;
        }
    }

    #[zbus(signal)]
    async fn seeked(ctxt: &SignalEmitter<'_>, position: i64) -> zbus::Result<()>;

    #[zbus(property)]
    async fn playback_status(&self) -> String {
        self.state
            .read()
            .map(|s| s.status.to_string())
            .unwrap_or_else(|_| "Stopped".to_string())
    }

    #[zbus(property)]
    async fn rate(&self) -> f64 {
        1.0
    }

    #[zbus(property)]
    async fn minimum_rate(&self) -> f64 {
        1.0
    }

    #[zbus(property)]
    async fn maximum_rate(&self) -> f64 {
        1.0
    }

    #[zbus(property)]
    async fn position(&self) -> i64 {
        self.state.read().map(|s| s.position_us).unwrap_or(0)
    }

    #[zbus(property)]
    async fn metadata(&self) -> HashMap<String, OwnedValue> {
        let snap = self.state.read().map(|s| s.clone()).unwrap_or_default();
        build_metadata_map(&snap)
    }

    #[zbus(property)]
    async fn can_go_next(&self) -> bool {
        true
    }

    #[zbus(property)]
    async fn can_go_previous(&self) -> bool {
        true
    }

    #[zbus(property)]
    async fn can_play(&self) -> bool {
        true
    }

    #[zbus(property)]
    async fn can_pause(&self) -> bool {
        true
    }

    #[zbus(property)]
    async fn can_seek(&self) -> bool {
        true
    }

    #[zbus(property)]
    async fn can_control(&self) -> bool {
        true
    }
}

fn build_metadata_map(snap: &PlayerSnapshot) -> HashMap<String, OwnedValue> {
    let mut map = HashMap::new();
    if let Ok(path) = ObjectPath::try_from(snap.track_object_path())
        && let Ok(val) = OwnedValue::try_from(Value::from(path))
    {
        map.insert("mpris:trackid".to_string(), val);
    }
    if snap.duration_us > 0
        && let Ok(val) = OwnedValue::try_from(Value::from(snap.duration_us))
    {
        map.insert("mpris:length".to_string(), val);
    }
    if !snap.title.is_empty()
        && let Ok(val) = OwnedValue::try_from(Value::from(snap.title.as_str()))
    {
        map.insert("xesam:title".to_string(), val);
    }
    if !snap.artist.is_empty()
        && let Ok(val) = OwnedValue::try_from(Value::from(vec![snap.artist.as_str()]))
    {
        map.insert("xesam:artist".to_string(), val);
    }
    if !snap.album.is_empty()
        && let Ok(val) = OwnedValue::try_from(Value::from(snap.album.as_str()))
    {
        map.insert("xesam:album".to_string(), val);
    }
    if let Some(ref cover) = snap.cover_url
        && let Ok(val) = OwnedValue::try_from(Value::from(cover.as_str()))
    {
        map.insert("mpris:artUrl".to_string(), val);
    }
    map
}
