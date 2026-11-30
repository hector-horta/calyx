use super::*;

#[test]
fn a_catalog_song_seeds_a_station() {
    assert_eq!(
        song_station_id("617154366").as_deref(),
        Some("ra.617154366")
    );
    assert_eq!(
        song_station_id("i.ABC123"),
        None,
        "library ids have no station"
    );
    assert_eq!(song_station_id(""), None);
}

#[test]
fn station_ids_are_checked_before_they_reach_a_url() {
    for ok in [
        "ra.617154366",
        "ra.u-cc7e4a963de46b6e",
        "ra.q-MK3VCQ",
        "ra.a-27524431",
    ] {
        assert!(is_station_id(ok), "{ok}");
    }
    for bad in [
        "617154366",
        "ra.",
        "ra.1/../me",
        "ra.1?limit=999",
        "pl.123",
        &"ra.1".repeat(40),
    ] {
        assert!(!is_station_id(bad), "{bad}");
    }
}

#[test]
fn live_and_odd_stations_are_left_out() {
    let body = json!({ "data": [
        { "id": "ra.u-1", "attributes": { "name": "My Station", "isLive": false } },
        { "id": "ra.978194965", "attributes": { "name": "Apple Music 1", "isLive": true } },
        { "id": "ra.a-2", "attributes": { "name": "Artist" } },
        { "id": "bad id", "attributes": { "name": "Broken" } },
        { "id": "ra.3" }
    ]});
    let names: Vec<_> = parse_stations(&body).into_iter().map(|s| s.name).collect();
    assert_eq!(names, ["My Station", "Artist"]);
}

#[test]
fn only_songs_come_out_of_a_station_answer() {
    let song = |id: &str| {
        json!({
            "id": id, "type": "songs",
            "attributes": { "name": "Song", "artistName": "Artist", "albumName": "Album",
                            "durationInMillis": 200000, "playParams": { "id": id } }
        })
    };
    let body = json!({ "data": [song("1"), { "id": "2", "type": "music-videos" }, song("3")] });
    let ids: Vec<_> = parse_songs(&body, "uy")
        .unwrap()
        .into_iter()
        .map(|t| t.id)
        .collect();
    assert_eq!(ids, ["1", "3"]);
}

#[test]
fn interleave_takes_turns_between_lists() {
    let track = |id: &str| Track {
        id: id.to_string(),
        title: id.to_string(),
        artist: "A".into(),
        album: "B".into(),
        duration_ms: 1,
        storefront: "uy".into(),
        preview_url: None,
        artwork_url: None,
        library_song_id: None,
        is_lossless: false,
        album_id: None,
    };
    let lists = vec![vec![track("a1"), track("a2")], vec![track("b1")], vec![]];
    let ids: Vec<_> = interleave(lists).into_iter().map(|t| t.id).collect();
    assert_eq!(ids, ["a1", "b1", "a2"]);
}
