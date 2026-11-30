//! The next song, queued in the sink right behind the playing one so it
//! starts without a gap. Until its first sample plays it can be called off:
//! it then ends at once and the sink runs dry as if nothing was queued.

use crate::spectrum::SpectrumFrame;
use rodio::source::SeekError;
use rodio::{Sample, Source};
use std::sync::Arc;
use std::sync::atomic::{AtomicU8, Ordering};
use std::time::Duration;

const PENDING: u8 = 0;
const STARTED: u8 = 1;
const CANCELLED: u8 = 2;

/// Whether the staged song is waiting, playing or called off; shared by the
/// engine and the source in the audio thread.
#[derive(Clone, Default)]
pub(crate) struct StageState(Arc<AtomicU8>);

impl StageState {
    /// Calls the song off; false when it has already started playing.
    pub(crate) fn cancel(&self) -> bool {
        match self
            .0
            .compare_exchange(PENDING, CANCELLED, Ordering::AcqRel, Ordering::Acquire)
        {
            Ok(_) => true,
            Err(now) => now == CANCELLED,
        }
    }

    /// Marks it as playing (the clock says so when there is no audio device);
    /// false when it was called off.
    pub(crate) fn start(&self) -> bool {
        match self
            .0
            .compare_exchange(PENDING, STARTED, Ordering::AcqRel, Ordering::Acquire)
        {
            Ok(_) => true,
            Err(now) => now == STARTED,
        }
    }

    /// True once its first sample has been played.
    pub(crate) fn started(&self) -> bool {
        self.0.load(Ordering::Acquire) == STARTED
    }
}

/// What the engine needs once the staged song becomes the current one.
pub(crate) struct NextTrack {
    pub(crate) state: StageState,
    pub(crate) duration: Duration,
    pub(crate) spectrum: Vec<SpectrumFrame>,
}

/// What happened to the current song since the last poll.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrackEnd {
    /// Still playing (or paused, or nothing loaded).
    Continuing,
    /// It ended and the staged song took over without a gap.
    Joined,
    /// It ended with nothing staged: the engine has stopped.
    Finished,
}

/// The length of `samples` interleaved samples, to the millisecond (the UI
/// shows it, a 30 s preview too).
pub(crate) fn pcm_duration(channels: u16, sample_rate: u32, samples: usize) -> Duration {
    let frames = samples as u64 / u64::from(channels).max(1);
    Duration::from_millis(frames * 1000 / u64::from(sample_rate).max(1))
}

/// A source that plays only if it was not called off before its first sample.
pub(crate) struct Staged<S> {
    inner: S,
    state: StageState,
}

impl<S> Staged<S> {
    pub(crate) fn new(inner: S, state: StageState) -> Self {
        Self { inner, state }
    }
}

impl<S> Iterator for Staged<S>
where
    S: Source,
    S::Item: Sample,
{
    type Item = S::Item;

    fn next(&mut self) -> Option<S::Item> {
        if !self.state.start() {
            return None;
        }
        self.inner.next()
    }
}

impl<S> Source for Staged<S>
where
    S: Source,
    S::Item: Sample,
{
    fn current_frame_len(&self) -> Option<usize> {
        if self.state.0.load(Ordering::Acquire) == CANCELLED {
            return Some(0);
        }
        self.inner.current_frame_len()
    }

    fn channels(&self) -> u16 {
        self.inner.channels()
    }

    fn sample_rate(&self) -> u32 {
        self.inner.sample_rate()
    }

    fn total_duration(&self) -> Option<Duration> {
        self.inner.total_duration()
    }

    fn try_seek(&mut self, pos: Duration) -> Result<(), SeekError> {
        self.inner.try_seek(pos)
    }
}

#[cfg(test)]
#[path = "../tests/unit/audio_staged.rs"]
mod tests;
