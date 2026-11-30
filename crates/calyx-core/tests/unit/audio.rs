use super::*;

fn headless() -> NativeAudioEngine {
    NativeAudioEngine::with_output(None, None)
}

fn one_second_track() -> DecodedTrack {
    DecodedTrack {
        channels: 1,
        sample_rate: 8_000,
        pcm: vec![0; 8_000],
        spectrum: vec![[7; SPECTRUM_BANDS]; 20],
    }
}

#[test]
fn test_empty_audio_buffer_returns_error() {
    assert!(headless().play_encoded_bytes(Vec::new()).is_err());
}

#[test]
fn pause_freezes_progress_and_resume_continues() {
    let engine = headless();
    engine.play_decoded(one_second_track()).unwrap();
    assert_eq!(engine.status(), PlaybackStatus::Playing);
    assert_eq!(engine.progress().1, Duration::from_secs(1));

    engine.toggle_pause();
    assert_eq!(engine.status(), PlaybackStatus::Paused);
    let frozen = engine.progress().0;
    std::thread::sleep(Duration::from_millis(30));
    assert_eq!(engine.progress().0, frozen);

    engine.toggle_pause();
    std::thread::sleep(Duration::from_millis(30));
    assert!(engine.progress().0 > frozen);
}

#[test]
fn stop_silences_spectrum_and_resets_progress() {
    let engine = headless();
    engine.play_decoded(one_second_track()).unwrap();
    assert_eq!(engine.current_spectrum(), [7; SPECTRUM_BANDS]);
    engine.stop();
    assert_eq!(engine.status(), PlaybackStatus::Stopped);
    assert_eq!(engine.current_spectrum(), [0; SPECTRUM_BANDS]);
    assert_eq!(engine.progress().0, Duration::ZERO);
}

#[test]
fn headless_playback_finishes_when_the_time_runs_out() {
    let engine = headless();
    engine.play_decoded(one_second_track()).unwrap();
    assert_eq!(engine.poll_end(), TrackEnd::Continuing);

    // 100 samples at 8 kHz last 12 ms.
    engine.play_decoded(short_track(100)).unwrap();
    assert_eq!(engine.progress().1, Duration::from_millis(12));
    std::thread::sleep(Duration::from_millis(30));
    assert_eq!(engine.poll_end(), TrackEnd::Finished);
    assert_eq!(engine.status(), PlaybackStatus::Stopped);
    assert_eq!(
        engine.poll_end(),
        TrackEnd::Continuing,
        "reported only once"
    );
}

fn short_track(samples: usize) -> DecodedTrack {
    let mut track = one_second_track();
    track.pcm.truncate(samples);
    track
}

#[test]
fn a_staged_song_takes_over_when_the_current_one_ends() {
    let engine = headless();
    engine.play_decoded(short_track(100)).unwrap();
    let mut next = one_second_track();
    next.spectrum = vec![[3; SPECTRUM_BANDS]; 20];
    assert!(engine.stage_next(next));
    assert_eq!(engine.poll_end(), TrackEnd::Continuing);

    std::thread::sleep(Duration::from_millis(30));
    assert_eq!(engine.poll_end(), TrackEnd::Joined);
    assert_eq!(engine.status(), PlaybackStatus::Playing);
    let (elapsed, total) = engine.progress();
    assert_eq!(total, Duration::from_secs(1));
    // The time played past the first song's end carries over, roughly.
    assert!(elapsed < Duration::from_millis(500), "{elapsed:?}");
    assert_eq!(engine.current_spectrum(), [3; SPECTRUM_BANDS]);
    assert_eq!(
        engine.poll_end(),
        TrackEnd::Continuing,
        "reported only once"
    );
}

#[test]
fn an_unstaged_song_does_not_play() {
    let engine = headless();
    engine.play_decoded(short_track(100)).unwrap();
    assert!(engine.stage_next(one_second_track()));
    assert!(engine.unstage());
    assert!(!engine.unstage(), "nothing left to call off");
    std::thread::sleep(Duration::from_millis(30));
    assert_eq!(engine.poll_end(), TrackEnd::Finished);
}

#[test]
fn nothing_is_staged_without_a_current_song() {
    assert!(!headless().stage_next(one_second_track()));
}

#[test]
fn playing_another_song_drops_the_staged_one() {
    let engine = headless();
    engine.play_decoded(one_second_track()).unwrap();
    assert!(engine.stage_next(one_second_track()));
    engine.play_decoded(short_track(100)).unwrap();
    assert!(!engine.unstage(), "the new song starts with nothing staged");
}

#[test]
fn volume_is_clamped() {
    let engine = headless();
    engine.set_volume(3.0);
    assert_eq!(engine.lock().volume, 1.0);
}

#[test]
fn seeking_moves_the_clock_and_stops_at_the_end() {
    let engine = headless();
    engine.play_decoded(one_second_track()).unwrap();
    assert_eq!(
        engine.seek(Duration::from_millis(600)),
        Duration::from_millis(600)
    );
    assert!(engine.progress().0 >= Duration::from_millis(600));
    // Past the end: clamped to the track's length.
    assert_eq!(engine.seek(Duration::from_secs(9)), Duration::from_secs(1));
}

#[test]
fn seeking_while_paused_keeps_the_new_position_frozen() {
    let engine = headless();
    engine.play_decoded(one_second_track()).unwrap();
    engine.toggle_pause();
    engine.seek(Duration::from_millis(300));
    std::thread::sleep(Duration::from_millis(30));
    assert_eq!(engine.progress().0, Duration::from_millis(300));
    assert_eq!(engine.status(), PlaybackStatus::Paused);
}

#[test]
fn seeking_when_stopped_does_nothing() {
    let engine = headless();
    assert_eq!(engine.seek(Duration::from_secs(5)), Duration::ZERO);
}
