use crate::audio_staged::{NextTrack, StageState, Staged, TrackEnd, pcm_duration};
use crate::decode::{DecodedTrack, decode_track};
use crate::eq_presets::Gains;
use crate::equalizer::{EqControl, Equalized};
use crate::error::{CalyxError, CalyxResult};
use crate::models::PlaybackStatus;
use crate::spectrum::{FRAME_MS, SPECTRUM_BANDS, SpectrumFrame};
use rodio::{OutputStream, OutputStreamHandle, Sink, buffer::SamplesBuffer};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};
use tracing::info;

/// Everything that changes during playback, behind one lock so readers never
/// see a half-updated state and there is no lock ordering to get wrong.
struct PlayerState {
    sink: Option<Sink>,
    volume: f32,
    duration: Duration,
    /// When the current playing stretch started (None while paused/stopped).
    started_at: Option<Instant>,
    /// Time played before the current stretch (sum of earlier stretches).
    accumulated: Duration,
    status: PlaybackStatus,
    spectrum: Vec<SpectrumFrame>,
    /// The song queued behind the current one (gapless), if any.
    next: Option<NextTrack>,
}

impl PlayerState {
    fn elapsed(&self) -> Duration {
        self.accumulated + self.started_at.map(|t| t.elapsed()).unwrap_or_default()
    }
}

pub struct NativeAudioEngine {
    _stream: Option<OutputStream>,
    handle: Option<OutputStreamHandle>,
    state: Mutex<PlayerState>,
    /// The equalizer curve every song plays through.
    eq: Arc<EqControl>,
}

impl NativeAudioEngine {
    pub fn new() -> CalyxResult<Self> {
        let (stream, handle) = match OutputStream::try_default() {
            Ok((s, h)) => (Some(s), Some(h)),
            Err(e) => {
                info!("Audio output device unavailable ({e}), running in headless mode");
                (None, None)
            }
        };
        Ok(Self::with_output(stream, handle))
    }

    fn with_output(stream: Option<OutputStream>, handle: Option<OutputStreamHandle>) -> Self {
        Self {
            _stream: stream,
            handle,
            state: Mutex::new(PlayerState {
                sink: None,
                volume: 0.85,
                duration: Duration::ZERO,
                started_at: None,
                accumulated: Duration::ZERO,
                status: PlaybackStatus::Stopped,
                spectrum: Vec::new(),
                next: None,
            }),
            eq: Arc::default(),
        }
    }

    fn lock(&self) -> MutexGuard<'_, PlayerState> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn play_encoded_bytes(&self, bytes: Vec<u8>) -> CalyxResult<()> {
        self.play_decoded(decode_track(bytes)?)
    }

    pub fn play_decoded(&self, track: DecodedTrack) -> CalyxResult<()> {
        let DecodedTrack {
            channels,
            sample_rate,
            pcm,
            spectrum,
        } = track;
        let duration = pcm_duration(channels, sample_rate, pcm.len());
        let volume = self.lock().volume;
        // Build the sink without holding the lock.
        let new_sink = match &self.handle {
            Some(handle) => {
                let sink = Sink::try_new(handle)
                    .map_err(|e| CalyxError::Audio(format!("Failed to create audio sink: {e}")))?;
                sink.set_volume(volume);
                let samples = SamplesBuffer::new(channels, sample_rate, pcm);
                sink.append(Equalized::new(samples, self.eq.clone()));
                sink.play();
                Some(sink)
            }
            None => None,
        };
        let mut st = self.lock();
        if let Some(old) = st.sink.take() {
            old.stop();
        }
        st.sink = new_sink;
        st.next = None;
        st.duration = duration;
        st.spectrum = spectrum;
        st.accumulated = Duration::ZERO;
        st.started_at = Some(Instant::now());
        st.status = PlaybackStatus::Playing;
        Ok(())
    }

    pub fn toggle_pause(&self) {
        let mut st = self.lock();
        match st.status {
            PlaybackStatus::Playing => {
                if let Some(sink) = st.sink.as_ref() {
                    sink.pause();
                }
                st.accumulated = st.elapsed();
                st.started_at = None;
                st.status = PlaybackStatus::Paused;
            }
            PlaybackStatus::Paused => {
                if let Some(sink) = st.sink.as_ref() {
                    sink.play();
                }
                st.started_at = Some(Instant::now());
                st.status = PlaybackStatus::Playing;
            }
            _ => {}
        }
    }

    pub fn stop(&self) {
        let mut st = self.lock();
        if let Some(sink) = st.sink.take() {
            sink.stop();
        }
        st.next = None;
        st.started_at = None;
        st.accumulated = Duration::ZERO;
        st.status = PlaybackStatus::Stopped;
    }

    /// Queues `track` right behind the current song, so it starts without a
    /// gap when that one ends. Replaces a song staged before; false (and
    /// nothing queued) when no song is loaded.
    pub fn stage_next(&self, track: DecodedTrack) -> bool {
        let mut st = self.lock();
        if st.status == PlaybackStatus::Stopped {
            return false;
        }
        if let Some(old) = st.next.take() {
            old.state.cancel();
        }
        let DecodedTrack {
            channels,
            sample_rate,
            pcm,
            spectrum,
        } = track;
        let duration = pcm_duration(channels, sample_rate, pcm.len());
        let state = StageState::default();
        if let Some(sink) = st.sink.as_ref() {
            let samples = SamplesBuffer::new(channels, sample_rate, pcm);
            let samples = Equalized::new(samples, self.eq.clone());
            sink.append(Staged::new(samples, state.clone()));
        }
        st.next = Some(NextTrack {
            state,
            duration,
            spectrum,
        });
        true
    }

    /// Calls off the staged song; false when there is none, or when it has
    /// already started (the next poll reports the join).
    pub fn unstage(&self) -> bool {
        let mut st = self.lock();
        let called_off = st.next.as_ref().is_some_and(|n| n.state.cancel());
        if called_off {
            st.next = None;
        }
        called_off
    }

    /// Jumps to `to` in the current track (never past its end) and returns
    /// the position used; when stopped, or when the sink refuses, nothing
    /// changes.
    pub fn seek(&self, to: Duration) -> Duration {
        let mut st = self.lock();
        if st.status == PlaybackStatus::Stopped {
            return st.elapsed();
        }
        let to = to.min(st.duration);
        if let Some(sink) = st.sink.as_ref()
            && let Err(e) = sink.try_seek(to)
        {
            info!("Seek to {to:?} failed: {}", e);
            return st.elapsed();
        }
        st.accumulated = to;
        st.started_at = if st.status == PlaybackStatus::Playing {
            Some(Instant::now())
        } else {
            None
        };
        to
    }

    /// Sets the equalizer curve; what plays moves to it within ~150 ms.
    pub fn set_eq(&self, gains: &Gains) {
        self.eq.set(gains);
    }

    pub fn set_volume(&self, volume: f32) {
        let mut st = self.lock();
        st.volume = volume.clamp(0.0, 1.0);
        if let Some(sink) = st.sink.as_ref() {
            sink.set_volume(st.volume);
        }
    }

    /// (elapsed, total) of the current track.
    pub fn progress(&self) -> (Duration, Duration) {
        let st = self.lock();
        (st.elapsed(), st.duration)
    }

    /// Reports, once, the end of the playing song: either the staged one
    /// took over (its length and spectrum become the current ones, and the
    /// time already played of it carries over), or nothing did and the
    /// engine stops.
    pub fn poll_end(&self) -> TrackEnd {
        let mut st = self.lock();
        if st.status != PlaybackStatus::Playing {
            return TrackEnd::Continuing;
        }
        // Without an audio device there is no sink to drain: go by the clock.
        let ran_out = st.elapsed() >= st.duration;
        let joined = st.next.as_ref().is_some_and(|n| match st.sink {
            Some(_) => n.state.started(),
            None => ran_out && n.state.start(),
        });
        if joined && let Some(next) = st.next.take() {
            let over = st.elapsed().saturating_sub(st.duration);
            st.accumulated = over.min(next.duration);
            st.started_at = Some(Instant::now());
            st.duration = next.duration;
            st.spectrum = next.spectrum;
            return TrackEnd::Joined;
        }
        let finished = match st.sink.as_ref() {
            Some(sink) => sink.empty(),
            None => ran_out,
        };
        if !finished {
            return TrackEnd::Continuing;
        }
        st.next = None;
        st.started_at = None;
        st.status = PlaybackStatus::Stopped;
        TrackEnd::Finished
    }

    pub fn status(&self) -> PlaybackStatus {
        self.lock().status
    }

    pub fn current_spectrum(&self) -> SpectrumFrame {
        const SILENT: SpectrumFrame = [0u8; SPECTRUM_BANDS];
        let st = self.lock();
        if st.status == PlaybackStatus::Stopped {
            return SILENT;
        }
        let idx = (st.elapsed().as_millis() / FRAME_MS as u128) as usize;
        st.spectrum.get(idx).copied().unwrap_or(SILENT)
    }
}

#[cfg(test)]
#[path = "../tests/unit/audio.rs"]
mod tests;
