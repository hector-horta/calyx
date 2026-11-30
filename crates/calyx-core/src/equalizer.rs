//! The 10-band equalizer: one peaking biquad (RBJ audio EQ cookbook) per
//! band, run on the samples as they play. The gains come from an
//! `EqControl` shared with the engine; when they change they move a small
//! step per block towards the new curve, so switching presets never clicks.
//! A preamp lowers the level by the largest boost, so no preset clips.

use crate::eq_presets::{BANDS_HZ, Gains};
use rodio::source::SeekError;
use rodio::{Sample, Source};
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

/// Frames between gain updates (about 6 ms at 44.1 kHz).
const BLOCK_FRAMES: usize = 256;
/// Most a band's gain moves per block: a full 12 dB change takes ~150 ms.
const STEP_DB: f32 = 0.5;
/// Width of each band: about an octave.
const Q: f32 = 1.4;

/// The curve the engine wants, read by every playing song.
#[derive(Default)]
pub struct EqControl {
    gains: [AtomicU32; 10],
}

impl EqControl {
    pub fn set(&self, gains: &Gains) {
        for (slot, g) in self.gains.iter().zip(gains) {
            slot.store(g.to_bits(), Ordering::Relaxed);
        }
    }

    pub fn get(&self) -> Gains {
        let mut out = [0.0; 10];
        for (g, slot) in out.iter_mut().zip(&self.gains) {
            *g = f32::from_bits(slot.load(Ordering::Relaxed));
        }
        out
    }
}

/// Normalized biquad coefficients (a0 = 1).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Biquad {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
}

impl Biquad {
    const IDENTITY: Self = Self {
        b0: 1.0,
        b1: 0.0,
        b2: 0.0,
        a1: 0.0,
        a2: 0.0,
    };

    /// A peaking filter at `freq` Hz; identity when flat or above Nyquist.
    pub(crate) fn peaking(freq: f32, gain_db: f32, sample_rate: u32) -> Self {
        let rate = sample_rate as f32;
        if gain_db == 0.0 || freq >= rate / 2.0 {
            return Self::IDENTITY;
        }
        let a = 10f32.powf(gain_db / 40.0);
        let (sin, cos) = (std::f32::consts::TAU * freq / rate).sin_cos();
        let alpha = sin / (2.0 * Q);
        let a0 = 1.0 + alpha / a;
        Self {
            b0: (1.0 + alpha * a) / a0,
            b1: -2.0 * cos / a0,
            b2: (1.0 - alpha * a) / a0,
            a1: -2.0 * cos / a0,
            a2: (1.0 - alpha / a) / a0,
        }
    }

    /// One sample through the filter (transposed direct form II).
    fn run(&self, x: f32, z: &mut [f32; 2]) -> f32 {
        let y = self.b0 * x + z[0];
        z[0] = self.b1 * x - self.a1 * y + z[1];
        z[1] = self.b2 * x - self.a2 * y;
        y
    }
}

/// `current` moved at most `STEP_DB` per band towards `target`.
pub(crate) fn step_towards(current: &Gains, target: &Gains) -> Gains {
    let mut out = *current;
    for (c, t) in out.iter_mut().zip(target) {
        *c += (t - *c).clamp(-STEP_DB, STEP_DB);
    }
    out
}

/// The level that keeps the largest boost from clipping.
pub(crate) fn preamp(gains: &Gains) -> f32 {
    let boost = gains.iter().fold(0.0f32, |m, g| m.max(*g));
    10f32.powf(-boost / 20.0)
}

/// A song's samples run through the equalizer.
pub(crate) struct Equalized<S> {
    inner: S,
    control: Arc<EqControl>,
    gains: Gains,
    filters: [Biquad; 10],
    level: f32,
    /// Filter memory per channel and band.
    memory: Vec<[[f32; 2]; 10]>,
    /// Channel of the next sample, and samples until the next gain update.
    channel: usize,
    until_update: usize,
}

impl<S: Source> Equalized<S>
where
    S::Item: Sample,
{
    /// Starts on the curve already set, so a new song does not fade in.
    pub(crate) fn new(inner: S, control: Arc<EqControl>) -> Self {
        let channels = usize::from(inner.channels().max(1));
        let mut eq = Self {
            inner,
            control,
            gains: [0.0; 10],
            filters: [Biquad::IDENTITY; 10],
            level: 1.0,
            memory: vec![[[0.0; 2]; 10]; channels],
            channel: 0,
            until_update: 0,
        };
        let target = eq.control.get();
        eq.apply(target);
        eq
    }

    fn apply(&mut self, gains: Gains) {
        let rate = self.inner.sample_rate();
        for ((filter, freq), gain) in self.filters.iter_mut().zip(BANDS_HZ).zip(gains) {
            *filter = Biquad::peaking(freq, gain, rate);
        }
        self.level = preamp(&gains);
        self.gains = gains;
    }
}

impl<S: Source> Iterator for Equalized<S>
where
    S::Item: Sample,
{
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        let x = self.inner.next()?.to_f32();
        if self.until_update == 0 {
            let target = self.control.get();
            if target != self.gains {
                self.apply(step_towards(&self.gains, &target));
            }
            self.until_update = BLOCK_FRAMES * self.memory.len();
        }
        self.until_update -= 1;
        let channels = self.memory.len();
        let Some(memory) = self.memory.get_mut(self.channel) else {
            return Some(x);
        };
        self.channel = (self.channel + 1) % channels;
        if self.gains.iter().all(|g| *g == 0.0) {
            return Some(x);
        }
        let y = self
            .filters
            .iter()
            .zip(memory.iter_mut())
            .fold(x, |s, (filter, z)| filter.run(s, z));
        Some((y * self.level).clamp(-1.0, 1.0))
    }
}

impl<S: Source> Source for Equalized<S>
where
    S::Item: Sample,
{
    fn current_frame_len(&self) -> Option<usize> {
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

    /// Clears the filters' memory: the jump would otherwise ring.
    fn try_seek(&mut self, pos: Duration) -> Result<(), SeekError> {
        self.inner.try_seek(pos)?;
        for m in &mut self.memory {
            *m = [[0.0; 2]; 10];
        }
        self.channel = 0;
        Ok(())
    }
}

#[cfg(test)]
#[path = "../tests/unit/equalizer.rs"]
mod tests;
