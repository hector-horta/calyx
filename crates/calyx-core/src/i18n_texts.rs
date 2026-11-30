//! The localized texts of lists, empty states, the player and login.

use crate::i18n::Language;

impl Language {
    pub fn col_title(&self) -> &'static str {
        match self {
            Self::Es => "Título",
            Self::En => "Title",
        }
    }
    pub fn col_artist(&self) -> &'static str {
        match self {
            Self::Es => "Artista",
            Self::En => "Artist",
        }
    }
    pub fn col_album(&self) -> &'static str {
        match self {
            Self::Es => "Álbum",
            Self::En => "Album",
        }
    }
    pub fn col_duration(&self) -> &'static str {
        match self {
            Self::Es => "Dur.",
            Self::En => "Time",
        }
    }
    pub fn lbl_up_next(&self) -> &'static str {
        match self {
            Self::Es => "A continuación",
            Self::En => "Up next",
        }
    }
    pub fn lbl_in_queue(&self) -> &'static str {
        match self {
            Self::Es => "en cola",
            Self::En => "in queue",
        }
    }
    pub fn msg_no_playlists(&self) -> &'static str {
        match self {
            Self::Es => {
                "No hay playlists cargadas. Presiona 5 para sincronizar o u para iniciar sesión."
            }
            Self::En => "No playlists loaded. Press 5 to sync or u to log in.",
        }
    }
    pub fn msg_queue_empty(&self) -> &'static str {
        match self {
            Self::Es => "La cola está vacía. Selecciona pistas y presiona a o n.",
            Self::En => "The queue is empty. Select tracks and press a or n.",
        }
    }
    pub fn search_placeholder(&self) -> &'static str {
        match self {
            Self::Es => {
                " 🔍 '/' busca canciones, artistas o álbumes · 'v' arma una cola según tu ánimo"
            }
            Self::En => {
                " 🔍 '/' searches songs, artists or albums · 'v' builds a queue from your mood"
            }
        }
    }
    /// Shown in the search bar while it waits for a mood ('v').
    pub fn vibe_example(&self) -> &'static str {
        match self {
            Self::Es => "ej. noche de lluvia, gym, viaje en ruta (Enter arma la cola, Esc sale)",
            Self::En => "e.g. rainy night, gym, road trip (Enter builds the queue, Esc leaves)",
        }
    }
    pub fn status_playing(&self) -> &'static str {
        match self {
            Self::Es => "▶  Reproduciendo",
            Self::En => "▶  Playing",
        }
    }
    pub fn status_paused(&self) -> &'static str {
        match self {
            Self::Es => "⏸  En Pausa",
            Self::En => "⏸  Paused",
        }
    }
    pub fn status_buffering(&self) -> &'static str {
        match self {
            Self::Es => "⏳  Cargando...",
            Self::En => "⏳  Buffering...",
        }
    }
    pub fn status_stopped(&self) -> &'static str {
        match self {
            Self::Es => "⏹  Detenido",
            Self::En => "⏹  Stopped",
        }
    }
    pub fn title_player(&self) -> &'static str {
        match self {
            Self::Es => " Reproductor ",
            Self::En => " Player ",
        }
    }
    pub fn title_cover(&self) -> &'static str {
        match self {
            Self::Es => " Portada ",
            Self::En => " Cover ",
        }
    }
    pub fn no_active_playback(&self) -> &'static str {
        match self {
            Self::Es => " Sin reproducción activa",
            Self::En => " No active playback",
        }
    }
    pub fn no_lyrics_track(&self) -> &'static str {
        match self {
            Self::Es => "♪ Letra no disponible",
            Self::En => "♪ Lyrics not available",
        }
    }
    pub fn no_lyrics(&self) -> &'static str {
        match self {
            Self::Es => "  ♪ Reproduce una canción para ver su letra sincronizada en vivo.",
            Self::En => "  ♪ Play a song to see live synchronized lyrics.",
        }
    }
    pub fn no_browser_guide(&self) -> &'static str {
        match self {
            Self::Es => "No se encontró navegador. Consulta 'Autenticación' en README.",
            Self::En => "No browser found. See 'Authentication' in README.",
        }
    }
    pub fn msg_login_safari_alert(&self) -> &'static str {
        match self {
            Self::Es => {
                "⚠️ Safari detectado: Haz clic en 'Permitir' cuando macOS te pida confirmación."
            }
            Self::En => "⚠️ Safari detected: Click 'Allow' when macOS prompts for permissions.",
        }
    }
    pub fn msg_login_opening(&self) -> &'static str {
        match self {
            Self::Es => {
                "Abriendo Apple Sign-In... Inicia sesión y la sesión se sincronizará automáticamente."
            }
            Self::En => "Opening Apple Sign-In... Log in and session will sync automatically.",
        }
    }
}
