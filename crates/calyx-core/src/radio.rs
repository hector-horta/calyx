//! Apple Music radio: the station a song seeds (`ra.<catalog song id>`), the
//! user's own stations (their personal one and the ones played recently),
//! and the songs a station plays next, ten at a time and never repeated.
//! Live stations (Apple Music 1...) are broadcasts calyx cannot play, so they
//! are left out. When a song's station does not answer, the top songs of
//! artists similar to the song's stand in.

use crate::api::AppleMusicClient;
use crate::apple_request::AppleRequest;
use crate::error::{CalyxError, CalyxResult};
use crate::models::Track;
use serde_json::{Value, json};

const ROOT: &str = "https://amp-api.music.apple.com/v1";
/// Songs asked per call to a station.
const BATCH: usize = 10;
/// Similar artists used by the fallback, and top songs taken from each.
const SIMILAR_ARTISTS: usize = 5;
const SONGS_PER_ARTIST: usize = 3;

/// A station that can be played.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Station {
    pub id: String,
    pub name: String,
}

/// The station seeded by `song_id`, when it is a catalog song id.
pub fn song_station_id(song_id: &str) -> Option<String> {
    let catalog = !song_id.is_empty() && song_id.bytes().all(|b| b.is_ascii_digit());
    catalog.then(|| format!("ra.{song_id}"))
}

/// Station ids go into a URL path: `ra.` and then letters, digits, `.`,
/// `-` or `_`, short.
pub fn is_station_id(id: &str) -> bool {
    id.len() <= 100
        && id.strip_prefix("ra.").is_some_and(|rest| {
            !rest.is_empty()
                && rest
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_'))
        })
}

/// The playable stations of a `stations` response, in order.
pub(crate) fn parse_stations(val: &Value) -> Vec<Station> {
    let items = val.get("data").and_then(Value::as_array);
    items
        .into_iter()
        .flatten()
        .filter(|s| s.pointer("/attributes/isLive").and_then(Value::as_bool) != Some(true))
        .filter_map(|s| {
            let id = s.get("id").and_then(Value::as_str)?;
            let name = s.pointer("/attributes/name").and_then(Value::as_str)?;
            is_station_id(id).then(|| Station {
                id: id.to_string(),
                name: name.to_string(),
            })
        })
        .collect()
}

/// The songs of a response's `data`, other kinds of items skipped.
pub(crate) fn parse_songs(val: &Value, storefront: &str) -> CalyxResult<Vec<Track>> {
    let songs: Vec<&Value> = val
        .get("data")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|item| item.get("type").and_then(Value::as_str) == Some("songs"))
        .collect();
    crate::library::parse_library_songs_json(&json!({ "data": songs }).to_string(), storefront)
}

/// The signed-in user's tokens, or an error asking to log in.
fn user_tokens(client: &AppleMusicClient, user: &str) -> CalyxResult<String> {
    let dev = client.developer_token.clone().filter(|t| !t.is_empty());
    match dev {
        Some(dev) if !user.is_empty() => Ok(dev),
        _ => Err(CalyxError::Auth("Radio needs a logged-in session".into())),
    }
}

/// The personal station first, then the recently played ones, no repeats.
pub(crate) async fn fetch_stations(
    client: &AppleMusicClient,
    user: &str,
) -> CalyxResult<Vec<Station>> {
    let dev = user_tokens(client, user)?;
    let sf = &client.storefront;
    let mut stations = Vec::new();
    for (path, what) in [
        (
            format!("catalog/{sf}/stations?filter[identity]=personal"),
            "personal station",
        ),
        (
            "me/recent/radio-stations?limit=25".to_string(),
            "recent stations",
        ),
    ] {
        let resp = client
            .http
            .get(format!("{ROOT}/{path}"))
            .apple_user(&dev, user)
            .send()
            .await?;
        for station in parse_stations(&client.parse_apple_json(resp, what).await?) {
            if !stations.contains(&station) {
                stations.push(station);
            }
        }
    }
    Ok(stations)
}

/// The next songs of `station`. Asking again brings new ones.
pub(crate) async fn next_tracks(
    client: &AppleMusicClient,
    user: &str,
    station: &str,
) -> CalyxResult<Vec<Track>> {
    if !is_station_id(station) {
        return Err(CalyxError::Validation(format!(
            "Invalid station id '{station}'"
        )));
    }
    let dev = user_tokens(client, user)?;
    let resp = client
        .http
        .post(format!(
            "{ROOT}/me/stations/next-tracks/{station}?limit={BATCH}"
        ))
        .apple_user(&dev, user)
        .body(Vec::new())
        .send()
        .await?;
    let val = client.parse_apple_json(resp, "station").await?;
    parse_songs(&val, &client.storefront)
}

/// GET on the catalog with the developer token only.
async fn catalog(client: &AppleMusicClient, path: &str, what: &str) -> CalyxResult<Value> {
    let dev = client.developer_token.as_deref().unwrap_or_default();
    let resp = client
        .http
        .get(format!("{ROOT}/catalog/{}/{path}", client.storefront))
        .apple(dev)
        .send()
        .await?;
    client.parse_apple_json(resp, what).await
}

/// The fallback: top songs of artists similar to `song_id`'s, taking turns
/// between artists.
pub(crate) async fn similar_artist_songs(
    client: &AppleMusicClient,
    song_id: &str,
) -> CalyxResult<Vec<Track>> {
    if song_station_id(song_id).is_none() {
        return Err(CalyxError::Validation(format!(
            "Not a catalog song: '{song_id}'"
        )));
    }
    let song = catalog(client, &format!("songs/{song_id}?include=artists"), "song").await?;
    let artist = song
        .pointer("/data/0/relationships/artists/data/0/id")
        .and_then(Value::as_str)
        .filter(|id| id.bytes().all(|b| b.is_ascii_digit()))
        .ok_or_else(|| CalyxError::Validation("The song has no catalog artist".into()))?;
    let path = format!("artists/{artist}/view/similar-artists?limit={SIMILAR_ARTISTS}");
    let similar = catalog(client, &path, "similar artists").await?;
    let ids: Vec<&str> = similar
        .get("data")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|a| a.get("id").and_then(Value::as_str))
        .filter(|id| id.bytes().all(|b| b.is_ascii_digit()))
        .collect();
    let mut per_artist = Vec::new();
    for id in ids {
        let path = format!("artists/{id}/view/top-songs?limit={SONGS_PER_ARTIST}");
        if let Ok(val) = catalog(client, &path, "top songs").await {
            per_artist.push(parse_songs(&val, &client.storefront).unwrap_or_default());
        }
    }
    Ok(interleave(per_artist))
}

/// The first song of each list, then the second of each, and so on.
pub(crate) fn interleave(lists: Vec<Vec<Track>>) -> Vec<Track> {
    let mut iters: Vec<_> = lists.into_iter().map(Vec::into_iter).collect();
    let mut out = Vec::new();
    loop {
        let before = out.len();
        out.extend(iters.iter_mut().filter_map(Iterator::next));
        if out.len() == before {
            return out;
        }
    }
}

#[cfg(test)]
#[path = "../tests/unit/radio.rs"]
mod tests;
