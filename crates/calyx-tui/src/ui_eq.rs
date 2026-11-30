//! Popup of the 'e' equalizer picker: the presets on the left, the curve of
//! the selected one on the right as a line graph (dB over frequency).

use crate::app::TuiApp;
use crate::hints::{LABEL_STYLE, hint_bar};
use crate::ui_picker::centered;
use calyx_core::Language;
use calyx_core::eq_presets::{Gains, PRESETS};
use ratatui::{
    Frame,
    layout::{Constraint, Layout},
    style::{Color, Modifier, Style},
    symbols::Marker,
    text::Line,
    widgets::{Axis, Block, Borders, Chart, Clear, Dataset, GraphType, List, ListItem},
};

/// Widest preset name, in characters.
const NAME_COLS: usize = 13;
/// The graph's dB range: a little past the presets' ±6 dB.
const DB_RANGE: f64 = 7.0;

/// The curve as (band index, dB) points, one per band.
pub fn points(gains: &Gains) -> Vec<(f64, f64)> {
    gains
        .iter()
        .enumerate()
        .map(|(band, db)| (band as f64, f64::from(*db)))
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
    // A blank line between presets when the screen is tall enough.
    let roomy = frame.area().height >= PRESETS.len() as u16 * 2 + 2;
    let rows = if roomy { 2 } else { 1 };
    let area = centered(frame.area(), 66, PRESETS.len() as u16 * rows + 2);
    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::new().fg(Color::Cyan))
        .title_top(title)
        .title_bottom(hint_bar(&[
            ("↑↓", try_it, LABEL_STYLE),
            ("Enter", keep, LABEL_STYLE),
            ("Esc", back, LABEL_STYLE),
        ]));
    let inner = block.inner(area);
    frame.render_widget(Clear, area);
    frame.render_widget(block, area);
    let [list_area, graph_area] = Layout::horizontal([
        Constraint::Length(NAME_COLS as u16 + 4),
        Constraint::Fill(1),
    ])
    .areas(inner);

    let items: Vec<ListItem> = PRESETS
        .iter()
        .map(|p| {
            let mut lines = vec![Line::from(p.name(lang))];
            if roomy {
                lines.push(Line::from(""));
            }
            ListItem::new(lines)
        })
        .collect();
    let list = List::new(items).highlight_symbol("▶ ").highlight_style(
        Style::default()
            .fg(Color::Black)
            .bg(Color::Cyan)
            .add_modifier(Modifier::BOLD),
    );
    let mut state = picker.state.clone();
    frame.render_stateful_widget(list, list_area, &mut state);

    let selected = picker.state.selected().and_then(|i| PRESETS.get(i));
    let curve = points(&selected.map(|p| p.gains).unwrap_or_default());
    let zero = [(0.0, 0.0), (9.0, 0.0)];
    let datasets = vec![
        Dataset::default()
            .marker(Marker::Braille)
            .graph_type(GraphType::Line)
            .style(Style::new().fg(Color::DarkGray))
            .data(&zero),
        Dataset::default()
            .marker(Marker::Braille)
            .graph_type(GraphType::Line)
            .style(Style::new().fg(Color::Cyan))
            .data(&curve),
    ];
    let axis_style = Style::new().fg(Color::DarkGray);
    let chart = Chart::new(datasets)
        .x_axis(
            Axis::default()
                .bounds([0.0, 9.0])
                .style(axis_style)
                .labels(["32", "250", "2k", "16k"]),
        )
        .y_axis(
            Axis::default()
                .bounds([-DB_RANGE, DB_RANGE])
                .style(axis_style)
                .labels(["-6 dB", "0", "+6 dB"]),
        );
    frame.render_widget(chart, graph_area);
}

#[cfg(test)]
#[path = "../tests/unit/ui_eq.rs"]
mod tests;
