//! 'e': choose an equalizer preset. Moving through the list plays each one
//! live; Enter keeps it, Esc goes back to the one in use before. While the
//! picker is open it receives every key (see `main.rs`).

use crate::app::TuiApp;
use crate::messages_picker::PickerMsg;
use calyx_core::eq_presets::{PRESETS, Preset};
use crossterm::event::KeyCode;
use ratatui::widgets::ListState;

pub struct EqPicker {
    pub state: ListState,
    /// The preset in use when the picker opened.
    before: &'static Preset,
}

impl TuiApp {
    pub fn open_eq_picker(&mut self) {
        let at = PRESETS.iter().position(|p| p.id == self.eq_preset.id);
        self.eq_picker = Some(EqPicker {
            state: ListState::default().with_selected(Some(at.unwrap_or(0))),
            before: self.eq_preset,
        });
        self.say(PickerMsg::PickEq);
    }

    /// Plays everything through `preset` from now on.
    pub(crate) fn use_eq(&mut self, preset: &'static Preset) {
        self.eq_preset = preset;
        self.audio.set_eq(&preset.gains);
    }

    /// Keys while the picker is open: move (and hear), keep, or go back.
    pub fn eq_picker_key(&mut self, code: KeyCode) {
        let Some(picker) = self.eq_picker.as_mut() else {
            return;
        };
        let current = picker.state.selected().unwrap_or(0);
        let before = picker.before;
        match code {
            KeyCode::Down | KeyCode::Char('j') | KeyCode::Up | KeyCode::Char('k') => {
                let down = matches!(code, KeyCode::Down | KeyCode::Char('j'));
                let next = crate::picker::step(current, PRESETS.len(), down);
                picker.state.select(Some(next));
                if let Some(preset) = PRESETS.get(next) {
                    self.use_eq(preset);
                }
            }
            KeyCode::Enter => {
                self.eq_picker = None;
                self.say(PickerMsg::EqSet(self.eq_preset.name(self.language)));
            }
            KeyCode::Esc | KeyCode::Char('e') => {
                self.eq_picker = None;
                self.use_eq(before);
                self.say(PickerMsg::EqSet(before.name(self.language)));
            }
            _ => {}
        }
    }
}
