use super::*;
use calyx_core::queue::RepeatMode;

fn state(ids: &[&str], volume: f32) -> Listening {
    Listening {
        schema: SCHEMA,
        volume,
        shuffle: false,
        repeat: RepeatMode::Off,
        queue: ids
            .iter()
            .map(|id| calyx_core::Track {
                id: id.to_string(),
                title: "T".into(),
                artist: "A".into(),
                album: "B".into(),
                duration_ms: 1,
                storefront: "us".into(),
                preview_url: None,
                artwork_url: None,
                library_song_id: None,
                is_lossless: false,
                album_id: None,
            })
            .collect(),
        eq: "flat".into(),
    }
}

#[test]
fn the_fingerprint_follows_what_is_saved() {
    let base = fingerprint(&state(&["1", "2"], 0.5));
    assert_eq!(base, fingerprint(&state(&["1", "2"], 0.5)));
    assert_ne!(base, fingerprint(&state(&["2", "1"], 0.5)), "order counts");
    assert_ne!(base, fingerprint(&state(&["1", "2"], 0.6)), "volume counts");
    let mut shuffled = state(&["1", "2"], 0.5);
    shuffled.shuffle = true;
    assert_ne!(base, fingerprint(&shuffled), "shuffle counts");
    let mut repeating = state(&["1", "2"], 0.5);
    repeating.repeat = RepeatMode::One;
    assert_ne!(base, fingerprint(&repeating), "repeat counts");
    let mut equalized = state(&["1", "2"], 0.5);
    equalized.eq = "rock".into();
    assert_ne!(base, fingerprint(&equalized), "the equalizer counts");
}
