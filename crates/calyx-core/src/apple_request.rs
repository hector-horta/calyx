//! The headers every call to Apple Music's web APIs carries, in one place:
//! the developer token, the web player's Origin and Referer (Apple's APIs
//! expect them) and, for the user's own data, the Media-User-Token.

use reqwest::RequestBuilder;

const ORIGIN: &str = "https://music.apple.com";
const REFERER: &str = "https://music.apple.com/";

pub(crate) trait AppleRequest: Sized {
    /// Developer token plus the web player's Origin and Referer.
    fn apple(self, dev_token: &str) -> Self;
    /// `apple` plus the signed-in user's Media-User-Token.
    fn apple_user(self, dev_token: &str, user_token: &str) -> Self;
}

impl AppleRequest for RequestBuilder {
    fn apple(self, dev_token: &str) -> Self {
        self.header("Authorization", format!("Bearer {dev_token}"))
            .header("Origin", ORIGIN)
            .header("Referer", REFERER)
    }

    fn apple_user(self, dev_token: &str, user_token: &str) -> Self {
        self.apple(dev_token).header("Media-User-Token", user_token)
    }
}

#[cfg(test)]
#[path = "../tests/unit/apple_request.rs"]
mod tests;
