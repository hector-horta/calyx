use super::*;

fn song(title: &str, duration_ms: u64) -> Track {
    Track {
        id: "1".to_string(),
        title: title.to_string(),
        artist: "Tiësto".to_string(),
        album: "Adagio for Strings - Single".to_string(),
        duration_ms,
        storefront: "us".to_string(),
        preview_url: None,
        artwork_url: None,
        library_song_id: None,
        is_lossless: false,
        album_id: None,
    }
}

#[test]
fn the_same_recording_on_another_release_matches() {
    let a = song("Adagio for Strings (Radio Edit)", 222_000);
    assert!(is_same_recording(
        &a,
        &song("Adagio For Strings [Radio Edit]", 223_500)
    ));
    assert!(is_same_recording(
        &a,
        &song("Adagio for Strings - Radio Edit", 222_000)
    ));
}

#[test]
fn another_version_does_not_match() {
    let a = song("Adagio for Strings (Radio Edit)", 222_000);
    for other in [
        "Adagio for Strings (Phynn Remix)",
        "Adagio for Strings",
        "Adagio for Strings (Radio Edit) [Live]",
    ] {
        assert!(!is_same_recording(&a, &song(other, 222_000)), "{other}");
    }
    let plain = song("Digital Love", 301_000);
    assert!(!is_same_recording(
        &plain,
        &song("Digital Love - Remastered 2011", 301_000)
    ));
    assert!(!is_same_recording(
        &plain,
        &song("Digital Love (Live)", 301_000)
    ));
}

#[test]
fn credits_are_not_versions() {
    let a = song("Get Lucky", 248_000);
    assert!(is_same_recording(
        &a,
        &song("Get Lucky (feat. Pharrell Williams)", 248_000)
    ));
    assert!(is_same_recording(
        &a,
        &song("Get Lucky [with Nile Rodgers]", 248_000)
    ));
}

#[test]
fn a_bonus_track_label_is_not_a_version() {
    let a = song("The Bronze", 225_000);
    assert!(is_same_recording(
        &a,
        &song("The Bronze (Bonus Track)", 225_000)
    ));
}

#[test]
fn the_length_must_agree() {
    let a = song("Digital Love", 301_000);
    assert!(is_same_recording(&a, &song("Digital Love", 303_900)));
    assert!(!is_same_recording(&a, &song("Digital Love", 310_000)));
    assert!(!is_same_recording(&a, &song("Digital Love", 0)));
    assert!(!is_same_recording(
        &song("Digital Love", 0),
        &song("Digital Love", 0)
    ));
}
