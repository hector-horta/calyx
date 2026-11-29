//! Error texts that ask the user to do something, in the UI's language.
//! Technical error details stay in English: they only follow a message the
//! UI already translated ("Could not open the album: Apple song HTTP 404").

use crate::i18n::Language;
use std::sync::atomic::{AtomicU8, Ordering};

/// The UI language for error texts (process-wide; the TUI sets it at start
/// and when the user switches language with 'L'). English until set.
static UI_LANGUAGE: AtomicU8 = AtomicU8::new(1);

pub fn set_ui_language(lang: Language) {
    let code = match lang {
        Language::Es => 0,
        Language::En => 1,
    };
    UI_LANGUAGE.store(code, Ordering::Relaxed);
}

pub(crate) fn ui_language() -> Language {
    match UI_LANGUAGE.load(Ordering::Relaxed) {
        0 => Language::Es,
        _ => Language::En,
    }
}

/// Apple refused the session (HTTP 401/403).
pub(crate) fn session_expired(lang: Language, status: u16) -> String {
    match lang {
        Language::Es => {
            format!("Tu sesión de Apple venció (HTTP {status}): presiona 'u' para entrar de nuevo")
        }
        Language::En => {
            format!("Your Apple session expired (HTTP {status}): press 'u' to log in again")
        }
    }
}

/// The action needs a signed-in Apple Music account.
pub(crate) fn login_required(lang: Language) -> String {
    match lang {
        Language::Es => "Necesitas iniciar sesión en Apple Music: presiona 'u'".to_string(),
        Language::En => "You need to log in to Apple Music: press 'u'".to_string(),
    }
}

/// No browser to log in with.
pub(crate) fn no_browser(lang: Language) -> String {
    match lang {
        Language::Es => {
            "No se encontró un navegador compatible: presiona '?' para la guía manual".to_string()
        }
        Language::En => "No compatible browser found: press '?' for the manual guide".to_string(),
    }
}

/// The login window was closed before the login finished.
pub(crate) fn login_window_closed(lang: Language) -> String {
    match lang {
        Language::Es => "Se cerró la ventana de inicio de sesión antes de terminar".to_string(),
        Language::En => "The login window was closed before the login finished".to_string(),
    }
}

/// Nobody logged in within the 3 minutes calyx waits.
pub(crate) fn login_timeout(lang: Language) -> String {
    match lang {
        Language::Es => {
            "Se agotó el tiempo (3 min) esperando el inicio de sesión: presiona 'u' para reintentar"
                .to_string()
        }
        Language::En => {
            "Timed out (3 min) waiting for the login: press 'u' to try again".to_string()
        }
    }
}

/// The release is announced but its file for this OS is not uploaded yet.
pub(crate) fn release_not_published(lang: Language) -> String {
    match lang {
        Language::Es => {
            "los archivos de esta versión todavía no están publicados; reintenta en unos minutos"
                .to_string()
        }
        Language::En => {
            "this version's files are not published yet; try again in a few minutes".to_string()
        }
    }
}

/// The album's release left the catalog: it cannot be added again.
pub(crate) fn album_gone(lang: Language) -> String {
    match lang {
        Language::Es => "Apple retiró este álbum del catálogo; tus canciones de él siguen en tu \
                         biblioteca ('o' lo abre)"
            .to_string(),
        Language::En => "Apple removed this album from its catalog; your songs from it are \
                         still in your library ('o' opens it)"
            .to_string(),
    }
}

#[cfg(test)]
#[path = "../tests/unit/error_text.rs"]
mod tests;
