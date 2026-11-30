//! Popup of the 'e' equalizer picker: every preset with its curve.

use crate::app::TuiApp;
use crate::hints::{LABEL_STYLE, hint_bar};
use crate::player_spectrum::BAR_GLYPHS;
use crate::ui_picker::centered;
use calyx_core::Language;
use calyx_core::eq_presets::{Gains, PRESETS};
use ratatui::{
    Frame,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, List, ListItem},
};

/// Widest preset name, in characters.
const NAME_COLS: usize = 13;

/// A preset's curve, one bar per band: -6 dB lowest, +6 dB full.
pub fn curve(gains: &Gains) -> String {
    gains
        .iter()
        .map(|g| {
            let level = 1.0 + ((g + 6.0) / 12.0 * 7.0).round().clamp(0.0, 7.0);
            BAR_GLYPHS.get(level as usize).copied().unwrap_or(" ")
        })
        .collect()
}

pub fn render_eq_picker(frame: &mut Frame<'_>, app: &TuiApp) {
    let Some(picker) = &app.eq_picker else {
        return;
    };
    let lang = app.language;
    let (title, try_it, keep, back) = match lang {
        Language::Es => (" Ecualizador ", "Probar", "Usar", "Volver"),
        Language::En => (" Equalizer ", "Try", "Use", "Back"),
    };
    let items: Vec<ListItem> = PRESETS
        .iter()
        .map(|p| {
            ListItem::new(Line::from(vec![
                Span::raw(format!("{:<NAME_COLS$} ", p.name(lang))),
                Span::styled(curve(&p.gains), Style::new().fg(Color::Cyan)),
            ]))
        })
        .collect();
    let area = centered(frame.area(), 38, PRESETS.len() as u16 + 2);
    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::new().fg(Color::Cyan))
        .title_top(title)
        .title_bottom(hint_bar(&[
            ("↑↓", try_it, LABEL_STYLE),
            ("Enter", keep, LABEL_STYLE),
            ("Esc", back, LABEL_STYLE),
        ]));
    let list = List::new(items)
        .block(block)
        .highlight_symbol("▶ ")
        .highlight_style(
            Style::default()
                .fg(Color::Black)
                .bg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        );
    let mut state = picker.state.clone();
    frame.render_widget(Clear, area);
    frame.render_stateful_widget(list, area, &mut state);
}

#[cfg(test)]
#[path = "../tests/unit/ui_eq.rs"]
mod tests;
