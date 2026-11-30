//! Vibe mode: a queue from a mood typed in plain words ("noche de lluvia",
//! "gym", "late night coding"). No language model is involved: a bilingual
//! table turns the words into the short terms Apple's catalog search answers
//! well, and Apple's own editorial playlists do the curating. Their songs are
//! shuffled together, at most 2 per artist and never the same recording twice.

use crate::api::AppleMusicClient;
use crate::apple_request::AppleRequest;
use crate::error::{CalyxError, CalyxResult};
use crate::models::Track;
use crate::vibe_moods::MOODS;
use serde_json::Value;

/// Longest mood accepted, in characters.
pub const MAX_MOOD_CHARS: usize = 100;
/// Playlists mixed per page (each refill page takes the next ones).
const PAGE_PLAYLISTS: usize = 4;
/// Search terms used at most.
const MAX_TERMS: usize = 4;
/// Songs of one artist in one mix.
const PER_ARTIST: usize = 2;

/// Lowercase, no accents, words separated by single spaces.
pub fn normalize(text: &str) -> String {
    let plain: String = text
        .to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'ä' | 'â' => 'a',
            'é' | 'è' | 'ë' | 'ê' => 'e',
            'í' | 'ì' | 'ï' | 'î' => 'i',
            'ó' | 'ò' | 'ö' | 'ô' => 'o',
            'ú' | 'ù' | 'ü' | 'û' => 'u',
            'ñ' => 'n',
            c if c.is_alphanumeric() => c,
            _ => ' ',
        })
        .collect();
    plain.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The catalog terms for a mood: those of every mood its words name, or the
/// words as typed when none does.
pub fn search_terms(text: &str) -> Vec<String> {
    let padded = format!(" {} ", normalize(text));
    let mut terms: Vec<String> = Vec::new();
    for (words, mood_terms) in MOODS {
        if words.iter().any(|w| padded.contains(&format!(" {w} "))) {
            for term in *mood_terms {
                if !terms.iter().any(|t| t == term) {
                    terms.push((*term).to_string());
                }
            }
        }
    }
    if terms.is_empty() {
        terms.push(normalize(text));
    }
    terms.retain(|t| !t.is_empty());
    terms.truncate(MAX_TERMS);
    terms
}

/// Editorial playlists of a playlist search, best first. Artist-centred ones
/// ("… Essentials", "… Spotlight") are left out: they follow a name, not a mood.
pub(crate) fn editorial_playlists(val: &Value) -> Vec<String> {
    let items = val
        .pointer("/results/playlists/data")
        .and_then(Value::as_array);
    items
        .into_iter()
        .flatten()
        .filter(|p| {
            p.pointer("/attributes/playlistType")
                .and_then(Value::as_str)
                == Some("editorial")
        })
        .filter(|p| {
            let name = p
                .pointer("/attributes/name")
                .and_then(Value::as_str)
                .unwrap_or("");
            !["essentials", "spotlight"]
                .iter()
                .any(|w| name.to_lowercase().contains(w))
        })
        .filter_map(|p| p.get("id").and_then(Value::as_str))
        .filter(|id| is_playlist_id(id))
        .map(str::to_string)
        .collect()
}

/// Catalog playlist ids go into a URL path.
fn is_playlist_id(id: &str) -> bool {
    id.len() <= 64
        && id
            .strip_prefix("pl.")
            .is_some_and(|rest| !rest.is_empty() && rest.bytes().all(|b| b.is_ascii_alphanumeric()))
}

/// The playlists of every term, ranked: found by more terms first, then by
/// their best place in a search.
pub(crate) fn rank(per_term: &[Vec<String>]) -> Vec<String> {
    let mut scored: Vec<(String, usize, usize)> = Vec::new();
    for list in per_term {
        for (place, id) in list.iter().enumerate() {
            match scored.iter_mut().find(|(seen, ..)| seen == id) {
                Some((_, hits, best)) => {
                    *hits += 1;
                    *best = (*best).min(place);
                }
                None => scored.push((id.clone(), 1, place)),
            }
        }
    }
    scored.sort_by(|a, b| b.1.cmp(&a.1).then(a.2.cmp(&b.2)));
    scored.into_iter().map(|(id, ..)| id).collect()
}

/// The playlists' songs shuffled together, taking turns between playlists,
/// at most `PER_ARTIST` per artist and no recording twice.
pub(crate) fn mix(mut lists: Vec<Vec<Track>>) -> Vec<Track> {
    for list in &mut lists {
        shuffle(list);
    }
    let mut out: Vec<Track> = Vec::new();
    for track in crate::radio::interleave(lists) {
        let artist = normalize(&track.artist);
        let by_artist = out
            .iter()
            .filter(|t| normalize(&t.artist) == artist)
            .count();
        let repeat = out
            .iter()
            .any(|t| t.id == track.id || crate::song_match::is_same_recording(t, &track));
        if by_artist < PER_ARTIST && !repeat {
            out.push(track);
        }
    }
    out
}

/// Fisher-Yates with the queue's random pick.
fn shuffle<T>(items: &mut [T]) {
    for i in (1..items.len()).rev() {
        items.swap(i, crate::queue::random_index(i + 1));
    }
}

/// GET on the catalog with the developer token only; `query` is encoded.
async fn catalog(
    client: &AppleMusicClient,
    path: &str,
    query: &[(&str, &str)],
    what: &str,
) -> CalyxResult<Value> {
    let dev = client.developer_token.as_deref().unwrap_or_default();
    let url = format!(
        "https://amp-api.music.apple.com/v1/catalog/{}/{path}",
        client.storefront
    );
    let resp = client.http.get(url).query(query).apple(dev).send().await?;
    client.parse_apple_json(resp, what).await
}

/// One page of the mix for `mood`: page 0 mixes the best `PAGE_PLAYLISTS`
/// playlists, page 1 the next ones, and so on. Empty once they run out.
pub(crate) async fn vibe_tracks(
    client: &AppleMusicClient,
    mood: &str,
    page: usize,
) -> CalyxResult<Vec<Track>> {
    let mood = mood.trim();
    if mood.is_empty() || mood.chars().count() > MAX_MOOD_CHARS {
        return Err(CalyxError::Validation(
            "Type a mood of 1 to 100 characters".into(),
        ));
    }
    let mut per_term = Vec::new();
    for term in search_terms(mood) {
        let query = [
            ("term", term.as_str()),
            ("types", "playlists"),
            ("limit", "10"),
        ];
        if let Ok(val) = catalog(client, "search", &query, "playlist search").await {
            per_term.push(editorial_playlists(&val));
        }
    }
    let ranked = rank(&per_term);
    let mut lists = Vec::new();
    for id in ranked
        .iter()
        .skip(page * PAGE_PLAYLISTS)
        .take(PAGE_PLAYLISTS)
    {
        let path = format!("playlists/{id}/tracks");
        if let Ok(val) = catalog(client, &path, &[("limit", "100")], "playlist").await {
            lists.push(crate::radio::parse_songs(&val, &client.storefront).unwrap_or_default());
        }
    }
    Ok(mix(lists))
}

#[cfg(test)]
#[path = "../tests/unit/vibe.rs"]
mod tests;
