use super::*;
use serde_json::json;

fn track(id: &str, artist: &str) -> Track {
    Track {
        id: id.to_string(),
        title: format!("Song {id}"),
        artist: artist.to_string(),
        album: "Album".into(),
        duration_ms: 200_000,
        storefront: "uy".into(),
        preview_url: None,
        artwork_url: None,
        library_song_id: None,
        is_lossless: false,
        album_id: None,
    }
}

#[test]
fn normalize_drops_case_accents_and_punctuation() {
    assert_eq!(
        normalize("  Mañana, ¡CAFÉ!  y   Lluvia "),
        "manana cafe y lluvia"
    );
}

#[test]
fn moods_in_either_language_become_catalog_terms() {
    assert_eq!(
        search_terms("noche de lluvia tranquila"),
        ["chill", "relax", "rain", "lluvia"]
    );
    assert_eq!(search_terms("gym"), ["workout", "running"]);
    assert_eq!(
        search_terms("Late night CODING"),
        ["focus", "study", "late night", "midnight"]
    );
    assert_eq!(search_terms("road trip"), ["road trip", "driving"]);
}

#[test]
fn whole_words_only_and_unknown_words_are_searched_as_typed() {
    assert_eq!(
        search_terms("workout"),
        ["workout", "running"],
        "not 'work' as well"
    );
    assert_eq!(search_terms("Synthwave Ochentera"), ["synthwave ochentera"]);
    assert!(search_terms("¡¡!!").is_empty());
}

#[test]
fn only_editorial_playlists_about_a_mood_are_kept() {
    let p = |id: &str, name: &str, kind: &str| json!({ "id": id, "attributes": { "name": name, "playlistType": kind } });
    let body = json!({ "results": { "playlists": { "data": [
        p("pl.aaa", "Rain Sounds", "editorial"),
        p("pl.bbb", "Lofi for Coding", "external"),
        p("pl.ccc", "Maná Essentials", "editorial"),
        p("pl.ddd", "Bad Bunny: Fitness+ Spotlight", "editorial"),
        p("pl.e/../x", "Odd", "editorial"),
        p("pl.fff", "Vida relax", "editorial"),
    ]}}});
    assert_eq!(editorial_playlists(&body), ["pl.aaa", "pl.fff"]);
}

#[test]
fn playlists_found_by_more_terms_rank_first() {
    let per_term = vec![
        vec!["pl.a".to_string(), "pl.b".to_string()],
        vec!["pl.c".to_string(), "pl.b".to_string()],
    ];
    assert_eq!(rank(&per_term), ["pl.b", "pl.a", "pl.c"]);
}

#[test]
fn the_mix_keeps_two_songs_per_artist_and_no_repeats() {
    let a = vec![
        track("1", "Ana"),
        track("2", "Ana"),
        track("3", "Ana"),
        track("4", "Bo"),
    ];
    let b = vec![track("1", "Ana"), track("5", "Cy")];
    let mixed = mix(vec![a, b]);
    let ana = mixed.iter().filter(|t| t.artist == "Ana").count();
    assert_eq!(ana, 2);
    let mut ids: Vec<_> = mixed.iter().map(|t| t.id.as_str()).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), mixed.len());
    assert!(mixed.iter().any(|t| t.artist == "Bo") && mixed.iter().any(|t| t.artist == "Cy"));
}
