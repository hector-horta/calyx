//! Popup of the 'v' vibe prompt: a text field for the mood.

use crate::app::TuiApp;
use crate::hints::{LABEL_STYLE, hint_bar};
use crate::ui_picker::centered;
use calyx_core::Language;
use ratatui::{
    Frame,
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph},
};

pub fn render_vibe_prompt(frame: &mut Frame<'_>, app: &TuiApp) {
    let Some(mood) = &app.vibe_prompt else {
        return;
    };
    let (title, example, play, cancel) = match app.language {
        Language::Es => (
            " 🌀 Vibe ",
            "ej. noche de lluvia, gym, viaje en ruta",
            "Armar cola",
            "Cancelar",
        ),
        Language::En => (
            " 🌀 Vibe ",
            "e.g. rainy night, gym, road trip",
            "Build queue",
            "Cancel",
        ),
    };
    let area = centered(frame.area(), 64, 3);
    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::new().fg(Color::Magenta))
        .title_top(title)
        .title_bottom(hint_bar(&[
            ("Enter", play, LABEL_STYLE),
            ("Esc", cancel, LABEL_STYLE),
        ]));
    let line = if mood.is_empty() {
        Line::from(vec![
            Span::styled("█", Style::new().fg(Color::Yellow)),
            Span::styled(format!(" {example}"), Style::new().fg(Color::DarkGray)),
        ])
    } else {
        Line::from(vec![
            Span::raw(mood.clone()),
            Span::styled("█", Style::new().fg(Color::Yellow)),
        ])
    };
    frame.render_widget(Clear, area);
    frame.render_widget(Paragraph::new(line).block(block), area);
}
