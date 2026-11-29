use crate::error_text::{self, ui_language};
use thiserror::Error;

/// Technical variants carry English details. The variants that ask the user
/// to do something display in the UI's language (see `error_text`).
#[derive(Debug, Error)]
pub enum CalyxError {
    #[error("Network error: {0}")]
    Network(#[from] reqwest::Error),
    #[error("Database error: {0}")]
    Database(#[from] rusqlite::Error),
    #[error("JSON validation error: {0}")]
    Serialization(#[from] serde_json::Error),
    #[error("Widevine L3 DRM error: {0}")]
    Drm(String),
    #[error("Audio playback error: {0}")]
    Audio(String),
    #[error("Authentication error: {0}")]
    Auth(String),
    #[error("Invalid input: {0}")]
    Validation(String),
    /// Apple refused the session (HTTP 401/403).
    #[error("{}", error_text::session_expired(ui_language(), *.0))]
    SessionExpired(u16),
    /// The action needs a signed-in account.
    #[error("{}", error_text::login_required(ui_language()))]
    LoginRequired,
    /// No browser found to log in with.
    #[error("{}", error_text::no_browser(ui_language()))]
    NoBrowser,
    /// The login window closed before the login finished.
    #[error("{}", error_text::login_window_closed(ui_language()))]
    LoginWindowClosed,
    /// Nobody logged in within the wait.
    #[error("{}", error_text::login_timeout(ui_language()))]
    LoginTimeout,
    /// The song's release left the catalog; only the library keeps it.
    #[error("{}", error_text::album_gone(ui_language()))]
    AlbumGone,
}

pub type CalyxResult<T> = Result<T, CalyxError>;
