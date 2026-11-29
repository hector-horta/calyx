use super::*;

const PREVIEW: Duration = Duration::from_secs(30);

#[test]
fn a_playing_preview_shows_its_own_length() {
    for status in [PlaybackStatus::Playing, PlaybackStatus::Paused] {
        assert_eq!(shown_length(status, PREVIEW, 301_000), PREVIEW);
    }
}

#[test]
fn without_audio_loaded_the_catalog_length_is_shown() {
    assert_eq!(
        shown_length(PlaybackStatus::Stopped, PREVIEW, 301_000),
        Duration::from_millis(301_000)
    );
    assert_eq!(
        shown_length(PlaybackStatus::Playing, Duration::ZERO, 301_000),
        Duration::from_millis(301_000)
    );
}

#[test]
fn a_song_without_catalog_length_falls_back_to_the_audio() {
    assert_eq!(shown_length(PlaybackStatus::Stopped, PREVIEW, 0), PREVIEW);
}
