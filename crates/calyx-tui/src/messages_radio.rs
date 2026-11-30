//! Status-line messages of the radio: 'R' on a song and the stations tab (3).

use crate::notice::Tone;
use calyx_core::Language;

pub enum RadioMsg<'a> {
    /// A station is starting; its first songs are on their way.
    Starting(&'a str),
    /// The first songs arrived and play; the queue refills itself.
    Playing(&'a str),
    /// The song has no catalog id, so it seeds no station.
    NoStation(&'a str),
    Error(&'a str),
    LoadingStations,
    NoStations,
    StationsError(&'a str),
}

impl<'a> From<RadioMsg<'a>> for crate::messages::Msg<'a> {
    fn from(msg: RadioMsg<'a>) -> Self {
        crate::messages::Msg::Radio(msg)
    }
}

impl RadioMsg<'_> {
    pub fn text(&self, lang: Language) -> String {
        use Language::{En, Es};
        match (self, lang) {
            (RadioMsg::Starting(name), Es) => format!("Radio de '{name}': buscando canciones..."),
            (RadioMsg::Starting(name), En) => format!("Radio from '{name}': finding songs..."),
            (RadioMsg::Playing(name), Es) => {
                format!("📻 Radio de '{name}': la cola se rellena sola.")
            }
            (RadioMsg::Playing(name), En) => {
                format!("📻 Radio from '{name}': the queue refills itself.")
            }
            (RadioMsg::NoStation(title), Es) => {
                format!("'{title}' no tiene radio: no está en el catálogo de Apple.")
            }
            (RadioMsg::NoStation(title), En) => {
                format!("'{title}' has no radio: it is not in Apple's catalog.")
            }
            (RadioMsg::Error(err), Es) => format!("No se pudo cargar la radio: {err}"),
            (RadioMsg::Error(err), En) => format!("Could not load the radio: {err}"),
            (RadioMsg::LoadingStations, Es) => "Cargando tus estaciones...".to_string(),
            (RadioMsg::LoadingStations, En) => "Loading your stations...".to_string(),
            (RadioMsg::NoStations, Es) => {
                "Aún no hay estaciones: presiona R sobre una canción para crear una.".to_string()
            }
            (RadioMsg::NoStations, En) => {
                "No stations yet: press R on a song to start one.".to_string()
            }
            (RadioMsg::StationsError(err), Es) => format!("No se cargaron las estaciones: {err}"),
            (RadioMsg::StationsError(err), En) => format!("Could not load the stations: {err}"),
        }
    }

    pub fn tone(&self) -> Option<Tone> {
        match self {
            RadioMsg::Playing(..) => Some(Tone::Result),
            RadioMsg::NoStation(..) | RadioMsg::Error(..) | RadioMsg::StationsError(..) => {
                Some(Tone::Error)
            }
            _ => None,
        }
    }
}

#[cfg(test)]
#[path = "../tests/unit/messages_radio.rs"]
mod tests;
