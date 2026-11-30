use super::*;
use rodio::buffer::SamplesBuffer;

const RATE: u32 = 44_100;

fn sine(freq: f32, amplitude: f32, samples: usize) -> Vec<f32> {
    (0..samples)
        .map(|n| amplitude * (std::f32::consts::TAU * freq * n as f32 / RATE as f32).sin())
        .collect()
}

fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|s| s * s).sum::<f32>() / x.len() as f32).sqrt()
}

/// RMS gain of one filter on a sine, after it settles.
fn gain_of(filter: Biquad, freq: f32) -> f32 {
    let input = sine(freq, 0.5, 44_100);
    let mut z = [0.0; 2];
    let output: Vec<f32> = input.iter().map(|x| filter.run(*x, &mut z)).collect();
    rms(&output[22_050..]) / rms(&input[22_050..])
}

#[test]
fn a_peaking_band_boosts_its_frequency_and_leaves_far_ones() {
    let band = Biquad::peaking(1_000.0, 6.0, RATE);
    let at_centre = gain_of(band, 1_000.0);
    assert!(
        (at_centre - 10f32.powf(6.0 / 20.0)).abs() < 0.05,
        "{at_centre}"
    );
    let far = gain_of(band, 60.0);
    assert!((far - 1.0).abs() < 0.05, "{far}");
}

#[test]
fn flat_or_above_nyquist_is_the_identity() {
    assert_eq!(Biquad::peaking(1_000.0, 0.0, RATE), Biquad::IDENTITY);
    assert_eq!(Biquad::peaking(16_000.0, 6.0, 22_050), Biquad::IDENTITY);
}

#[test]
fn gains_move_a_small_step_at_a_time() {
    let mut target = [0.0; 10];
    target[0] = 6.0;
    target[1] = -0.2;
    let next = step_towards(&[0.0; 10], &target);
    assert_eq!(next[0], 0.5);
    assert_eq!(next[1], -0.2);
    assert!((preamp(&[6.0; 10]) - 0.501).abs() < 0.01);
    assert_eq!(preamp(&[-3.0; 10]), 1.0);
}

fn equalized(samples: Vec<i16>, gains: &Gains) -> Equalized<SamplesBuffer<i16>> {
    let control = Arc::new(EqControl::default());
    control.set(gains);
    Equalized::new(SamplesBuffer::new(2, RATE, samples), control)
}

#[test]
fn flat_passes_the_samples_through() {
    let pcm = vec![0i16, 16_384, -16_384, i16::MAX];
    let out: Vec<f32> = equalized(pcm.clone(), &[0.0; 10]).collect();
    let expected: Vec<f32> = pcm.iter().map(|s| s.to_f32()).collect();
    assert_eq!(out, expected);
}

#[test]
fn a_new_song_starts_on_the_curve_already_set() {
    let rock = crate::eq_presets::find("rock").gains;
    assert_eq!(equalized(vec![0; 4], &rock).gains, rock);
}

#[test]
fn the_strongest_preset_never_clips_a_full_scale_sine() {
    let loud: Vec<i16> = sine(64.0, 1.0, 88_200)
        .iter()
        .map(|s| (s * f32::from(i16::MAX)) as i16)
        .collect();
    let peak = equalized(loud, &crate::eq_presets::find("urbano").gains)
        .fold(0.0f32, |m, s| m.max(s.abs()));
    assert!(peak <= 1.0, "{peak}");
}

#[test]
fn seeking_clears_the_filter_memory() {
    let mut eq = equalized(vec![i16::MAX; 400], &crate::eq_presets::find("bass").gains);
    for _ in 0..100 {
        eq.next();
    }
    assert!(eq.memory.iter().flatten().flatten().any(|z| *z != 0.0));
    eq.try_seek(Duration::ZERO).unwrap();
    assert!(eq.memory.iter().flatten().flatten().all(|z| *z == 0.0));
}
