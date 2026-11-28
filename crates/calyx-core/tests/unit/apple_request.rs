use super::*;

fn headers(req: RequestBuilder) -> reqwest::header::HeaderMap {
    req.build().unwrap().headers().clone()
}

#[test]
fn apple_sets_the_token_and_the_web_player_origin() {
    let h = headers(
        reqwest::Client::new()
            .get("https://amp-api.music.apple.com/v1/x")
            .apple("DEV"),
    );
    assert_eq!(h["Authorization"], "Bearer DEV");
    assert_eq!(h["Origin"], "https://music.apple.com");
    assert_eq!(h["Referer"], "https://music.apple.com/");
    assert!(!h.contains_key("Media-User-Token"));
}

#[test]
fn apple_user_adds_the_user_token() {
    let req = reqwest::Client::new()
        .get("https://amp-api.music.apple.com/v1/me/x")
        .apple_user("DEV", "USER");
    let h = headers(req);
    assert_eq!(h["Authorization"], "Bearer DEV");
    assert_eq!(h["Media-User-Token"], "USER");
    assert_eq!(h["Origin"], "https://music.apple.com");
}
