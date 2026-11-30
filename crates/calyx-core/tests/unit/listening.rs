use super::*;

fn track(id: &str) -> Track {
    Track {
        id: id.to_string(),
        title: format!("Song {id}"),
        artist: "Artist".to_string(),
        album: "Album".to_string(),
        duration_ms: 180_000,
        storefront: "us".to_string(),
        preview_url: None,
        artwork_url: None,
        library_song_id: None,
        is_lossless: false,
        album_id: None,
    }
}

/// A fresh folder of its own: the test removes it at the end.
fn temp_file(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("calyx_listening_{name}_{}", std::process::id()));
    std::fs::remove_dir_all(&dir).ok();
    dir.join("listening.json")
}

fn sample() -> Listening {
    Listening {
        schema: SCHEMA,
        volume: 0.4,
        shuffle: true,
        repeat: RepeatMode::All,
        queue: vec![track("1"), track("2")],
        eq: "urbano".to_string(),
    }
}

#[test]
fn a_saved_session_loads_back_the_same() {
    let path = temp_file("round");
    sample().save(&path).unwrap();
    assert_eq!(Listening::load(&path), Some(sample()));
    assert!(!path.with_extension("json.tmp").exists());
    std::fs::remove_dir_all(path.parent().unwrap()).ok();
}

#[test]
fn loading_cleans_up_what_it_reads() {
    let path = temp_file("clean");
    let mut odd = sample();
    odd.volume = 7.0;
    odd.queue.push(Track {
        title: String::new(),
        ..track("3")
    });
    odd.save(&path).unwrap();
    let back = Listening::load(&path).unwrap();
    assert_eq!(back.volume, 1.0);
    assert_eq!(back.queue.len(), 2, "the song without a title is dropped");
    std::fs::remove_dir_all(path.parent().unwrap()).ok();
}

#[test]
fn a_missing_broken_or_foreign_file_is_ignored() {
    let path = temp_file("bad");
    assert_eq!(Listening::load(&path), None);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, "{ not json").unwrap();
    assert_eq!(Listening::load(&path), None);
    let mut future = sample();
    future.schema = 99;
    future.save(&path).unwrap();
    assert_eq!(Listening::load(&path), None);
    std::fs::remove_dir_all(path.parent().unwrap()).ok();
}

#[test]
fn a_file_from_before_the_equalizer_loads_as_flat() {
    let path = temp_file("no_eq");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let old = r#"{"schema":1,"volume":0.5,"shuffle":false,"repeat":"Off","queue":[]}"#;
    std::fs::write(&path, old).unwrap();
    assert_eq!(Listening::load(&path).unwrap().eq, "flat");
    std::fs::remove_dir_all(path.parent().unwrap()).ok();
}
