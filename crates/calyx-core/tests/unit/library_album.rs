use super::*;

#[test]
fn album_ref_reads_the_library_album() {
    let body = r#"{"data":[{"id":"l.2OsPz4t","attributes":{"name":"Kitsuné : À cause des garçons (Remixes) - EP"}}]}"#;
    assert_eq!(
        album_ref(body),
        Some((
            "l.2OsPz4t".to_string(),
            "Kitsuné : À cause des garçons (Remixes) - EP".to_string()
        ))
    );
}

#[test]
fn album_ref_rejects_ids_that_could_change_the_url() {
    for id in ["l.", "l.a/../b", "1440857781", "l.a?x=1"] {
        let body = format!(r#"{{"data":[{{"id":"{id}","attributes":{{"name":"x"}}}}]}}"#);
        assert_eq!(album_ref(&body), None, "{id}");
    }
    assert_eq!(album_ref(r#"{"data":[]}"#), None);
    assert_eq!(album_ref("not json"), None);
}

#[tokio::test]
async fn needs_a_session_and_a_library_song_id() {
    let http = Client::new();
    assert!(matches!(
        fetch_library_album_of(&http, "", "", "i.abc", "us").await,
        Err(CalyxError::LoginRequired)
    ));
    assert!(matches!(
        fetch_library_album_of(&http, "dev", "usr", "468319426", "us").await,
        Err(CalyxError::Validation(_))
    ));
}

#[test]
fn only_apple_answers_count_as_a_missing_album() {
    assert!(catalog_answered(&CalyxError::Drm(
        "Apple song HTTP 404".into()
    )));
    assert!(catalog_answered(&CalyxError::Validation("No album".into())));
    assert!(!catalog_answered(&CalyxError::SessionExpired(401)));
    assert!(!catalog_answered(&CalyxError::LoginRequired));
}

fn song(library_song_id: Option<&str>) -> Track {
    Track {
        id: "468319426".to_string(),
        title: "Song".to_string(),
        artist: "Artist".to_string(),
        album: "Album".to_string(),
        duration_ms: 1_000,
        storefront: "us".to_string(),
        preview_url: None,
        artwork_url: None,
        library_song_id: library_song_id.map(str::to_string),
        is_lossless: false,
        album_id: None,
    }
}

#[tokio::test]
async fn the_catalog_error_stays_when_the_library_cannot_explain_it() {
    let http = Client::new();
    let not_found = || CalyxError::Drm("Apple song HTTP 404".into());
    // Not a library song: nothing else to ask.
    let err = explain_missing_album(&http, "dev", "usr", &song(None), not_found()).await;
    assert!(matches!(err, CalyxError::Drm(_)));
    // An expired session is not a missing album.
    let expired = CalyxError::SessionExpired(401);
    let err = explain_missing_album(&http, "dev", "usr", &song(Some("i.abc")), expired).await;
    assert!(matches!(err, CalyxError::SessionExpired(401)));
    // Without a session the library is not asked either.
    let err = explain_missing_album(&http, "", "", &song(Some("i.abc")), not_found()).await;
    assert!(matches!(err, CalyxError::Drm(_)));
}
