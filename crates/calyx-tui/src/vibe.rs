//! 'v': type a mood ("noche de lluvia", "gym", "late night coding") and play
//! a queue mixed from Apple's editorial playlists for it (`calyx_core::vibe`).
//! It plays like a radio, refilling itself. While the prompt is open it
//! receives every key (see `main.rs`).

use crate::app::TuiApp;
use crate::messages_radio::RadioMsg;
use crate::radio::Source;
use calyx_core::vibe::MAX_MOOD_CHARS;
use crossterm::event::KeyCode;
use std::collections::HashSet;

impl TuiApp {
    pub fn open_vibe_prompt(&mut self) {
        self.vibe_prompt = Some(String::new());
        self.say(RadioMsg::PickVibe);
    }

    /// Keys while the prompt is open: type, erase, play with Enter, close with Esc.
    pub fn vibe_key(&mut self, code: KeyCode) {
        let Some(mood) = self.vibe_prompt.as_mut() else {
            return;
        };
        match code {
            KeyCode::Char(c) if mood.chars().count() < MAX_MOOD_CHARS => mood.push(c),
            KeyCode::Backspace => {
                mood.pop();
            }
            KeyCode::Enter => {
                let mood = mood.trim().to_string();
                if !mood.is_empty() {
                    self.vibe_prompt = None;
                    self.start_vibe(mood);
                }
            }
            KeyCode::Esc => self.vibe_prompt = None,
            _ => {}
        }
    }

    fn start_vibe(&mut self, mood: String) {
        let source = Source::Vibe {
            mood: mood.clone(),
            page: 0,
        };
        self.start_radio(source, mood, HashSet::new(), true);
    }
}
