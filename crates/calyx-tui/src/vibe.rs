//! 'v': the search bar takes a mood instead of a search ("noche de lluvia",
//! "gym", "late night coding"); Enter plays a queue mixed from Apple's
//! editorial playlists for it (`calyx_core::vibe`), refilling itself like a
//! radio.

use crate::app::TuiApp;
use crate::messages_radio::RadioMsg;
use crate::radio::Source;
use calyx_core::vibe::MAX_MOOD_CHARS;
use std::collections::HashSet;

impl TuiApp {
    /// 'v': starts typing a mood in the search bar.
    pub fn open_vibe_prompt(&mut self) {
        self.search_input.clear();
        self.vibe_editing = true;
        self.is_editing = true;
        self.say(RadioMsg::PickVibe);
    }

    /// Enter while the search bar holds a mood: plays it. The bar is left
    /// empty, so it does not read as a search.
    pub(crate) fn submit_vibe(&mut self) {
        self.vibe_editing = false;
        let mood: String = self
            .search_input
            .trim()
            .chars()
            .take(MAX_MOOD_CHARS)
            .collect();
        self.search_input.clear();
        if mood.is_empty() {
            return;
        }
        let source = Source::Vibe {
            mood: mood.clone(),
            page: 0,
        };
        self.start_radio(source, mood, HashSet::new(), true);
    }
}
