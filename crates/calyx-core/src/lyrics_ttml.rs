// lyrics_ttml.rs

use crate::apple_request::AppleRequest;
use crate::lyrics::LyricLine;
use reqwest::Client;
use serde_json::Value;

pub fn parse_ttml_time(s: &str) -> Option<u64> {
    let s = s.trim();
    if s.is_empty() {
        return None;
    }

    if s.contains(':') {
        let parts: Vec<&str> = s.split(':').collect();

        match parts.len() {
            2 => {
                let m: f64 = parts[0].parse().ok()?;
                let sec: f64 = parts[1].parse().ok()?;
                Some(((m * 60.0 + sec) * 1000.0) as u64)
            }
            3 => {
                let h: f64 = parts[0].parse().ok()?;
                let m: f64 = parts[1].parse().ok()?;
                let sec: f64 = parts[2].parse().ok()?;
                Some(((h * 3600.0 + m * 60.0 + sec) * 1000.0) as u64)
            }
            _ => None,
        }
    } else {
        let sec: f64 = s.parse().ok()?;
        Some((sec * 1000.0) as u64)
    }
}

pub fn decode_xml_entities(s: &str) -> String {
    s.replace("&amp;", "&")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
}

pub fn strip_xml_tags(s: &str) -> String {
    let mut out = String::new();
    let mut inside_tag = false;

    for c in s.chars() {
        if c == '<' {
            inside_tag = true;
        } else if c == '>' {
            inside_tag = false;
        } else if !inside_tag {
            out.push(c);
        }
    }

    out
}

pub fn parse_ttml(raw: &str) -> Vec<LyricLine> {
    let mut lines = Vec::new();
    let mut current_text = raw;

    while let Some((_, after_p)) = current_text.split_once("<p ") {
        let Some((tag_attrs, after_tag)) = after_p.split_once('>') else {
            break;
        };
        let Some((inner_content, after_close)) = after_tag.split_once("</p>") else {
            break;
        };
        let text = decode_xml_entities(&strip_xml_tags(inner_content))
            .trim()
            .to_string();

        if let Some((_, time_str)) = tag_attrs.split_once("begin=\"")
            && let Some((time_str, _)) = time_str.split_once('"')
            && let Some(time_ms) = parse_ttml_time(time_str)
            && !text.is_empty()
        {
            lines.push(LyricLine::new(time_ms, text));
        }

        current_text = after_close;
    }

    if !lines.is_empty() && lines.first().map(|l| l.time_ms >= 3000).unwrap_or(false) {
        lines.insert(0, LyricLine::new(0, "•••"));
    }

    lines
}

pub async fn fetch_apple_music_lyrics(
    http: &Client,
    dev_token: &str,
    user_token: &str,
    storefront: &str,
    song_id: &str,
) -> Option<Vec<LyricLine>> {
    if dev_token.is_empty() || song_id.is_empty() {
        return None;
    }

    let url =
        format!("https://amp-api.music.apple.com/v1/catalog/{storefront}/songs/{song_id}/lyrics");

    let resp = http
        .get(&url)
        .apple_user(dev_token, user_token)
        .timeout(std::time::Duration::from_secs(6))
        .send()
        .await
        .ok()?;

    if !resp.status().is_success() {
        return None;
    }

    let val: Value = resp.json().await.ok()?;
    let ttml = val
        .get("data")?
        .get(0)?
        .get("attributes")?
        .get("ttml")?
        .as_str()?;

    let parsed = parse_ttml(ttml);
    if parsed.is_empty() {
        None
    } else {
        Some(parsed)
    }
}

#[cfg(test)]
#[path = "../tests/unit/lyrics_ttml.rs"]
mod tests;
