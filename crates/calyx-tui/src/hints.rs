//! Single visual format for every keyboard hint: bold cyan key + dim label.

use ratatui::{
    style::{Color, Modifier, Style},
    text::{Line, Span},
};

pub const KEY_STYLE: Style = Style::new().fg(Color::Cyan).add_modifier(Modifier::BOLD);
pub const LABEL_STYLE: Style = Style::new().fg(Color::DarkGray);
const SEP: &str = " ── ";

/// The key framed in brackets (`[a]`), same format as the help screen.
pub fn key_span(key: &str, style: Style) -> Span<'static> {
    Span::styled(format!("[{key}]"), style)
}

/// `[key] label` with the standard styles; `label_style` lets callers tint the label.
pub fn hint(key: &'static str, label: &'static str, label_style: Style) -> [Span<'static>; 3] {
    [
        key_span(key, KEY_STYLE),
        Span::raw(" "),
        Span::styled(label, label_style),
    ]
}

/// A border title like `─[a] Encolar ── [n] A continuación─`.
pub fn hint_bar(items: &[(&'static str, &'static str, Style)]) -> Line<'static> {
    let mut spans = Vec::with_capacity(1 + items.len() * 3 + items.len().saturating_sub(1));
    spans.push(Span::raw("─"));
    for (i, (key, label, style)) in items.iter().enumerate() {
        if i > 0 {
            spans.push(Span::raw(SEP));
        }
        spans.extend(hint(key, label, *style));
    }
    spans.push(Span::raw("─"));
    Line::from(spans)
}

/// Like `hint_bar`, but drops hints from the end until it fits in `max_width`
/// columns (put the important keys first). The first hint is always kept.
pub fn hint_bar_fit(
    items: &[(&'static str, &'static str, Style)],
    max_width: usize,
) -> Line<'static> {
    let mut count = items.len();
    loop {
        let line = hint_bar(items.get(..count).unwrap_or(items));
        if count <= 1 || line.width() <= max_width {
            return line;
        }
        count -= 1;
    }
}

/// A navigation tab: same `[key] label` format; the active tab is shown inverted.
pub fn tab(key: &'static str, label: &'static str, active: bool) -> [Span<'static>; 3] {
    if active {
        let s = Style::new()
            .fg(Color::Black)
            .bg(Color::Cyan)
            .add_modifier(Modifier::BOLD);
        [
            key_span(key, s),
            Span::styled(" ", s),
            Span::styled(label, s),
        ]
    } else {
        hint(key, label, Style::new().fg(Color::Cyan))
    }
}

/// Joins tabs with the standard separator, wrapped in border dashes.
pub fn tab_bar(tabs: Vec<[Span<'static>; 3]>) -> Line<'static> {
    let mut spans = Vec::with_capacity(1 + tabs.len() * 3 + tabs.len().saturating_sub(1));
    spans.push(Span::raw("─"));
    for (i, t) in tabs.into_iter().enumerate() {
        if i > 0 {
            spans.push(Span::raw(SEP));
        }
        spans.extend(t);
    }
    spans.push(Span::raw("─"));
    Line::from(spans)
}

#[cfg(test)]
#[path = "../tests/unit/hints.rs"]
mod tests;
