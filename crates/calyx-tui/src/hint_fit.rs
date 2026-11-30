//! Hint bars that fit narrow boxes: they compact in steps before any hint is
//! dropped, and then say how many were left out (`? +3`).

use crate::hints::{KEY_STYLE, LABEL_STYLE};
use ratatui::{
    style::Style,
    text::{Line, Span},
};

/// A key hint and the shorter forms it takes when space runs out.
#[derive(Clone, Copy)]
pub struct Hint {
    key: &'static str,
    short_key: &'static str,
    label: &'static str,
    short: &'static str,
    style: Style,
}

impl Hint {
    pub const fn new(key: &'static str, label: &'static str) -> Self {
        Self {
            key,
            short_key: key,
            label,
            short: label,
            style: LABEL_STYLE,
        }
    }

    /// The label in narrow boxes.
    pub const fn short(mut self, short: &'static str) -> Self {
        self.short = short;
        self
    }

    /// The key's name in narrow boxes ("Espacio" → "Esp").
    pub const fn short_key(mut self, key: &'static str) -> Self {
        self.short_key = key;
        self
    }

    /// Tints the label.
    pub const fn style(mut self, style: Style) -> Self {
        self.style = style;
        self
    }
}

/// One way of drawing the bar.
#[derive(Clone, Copy)]
struct Step {
    sep: &'static str,
    short: bool,
    brackets: bool,
}

/// The tightest step; hints are dropped only past it.
const TIGHT: Step = Step {
    sep: " · ",
    short: true,
    brackets: false,
};

/// From roomiest to tightest: thinner separators, short labels, no brackets.
const STEPS: [Step; 4] = [
    Step {
        sep: " ── ",
        short: false,
        brackets: true,
    },
    Step {
        sep: " · ",
        short: false,
        brackets: true,
    },
    Step {
        sep: " · ",
        short: true,
        brackets: true,
    },
    TIGHT,
];

fn key_text(key: &str, step: Step) -> String {
    if step.brackets {
        format!("[{key}]")
    } else {
        key.to_string()
    }
}

/// The bar with `hints`, ending in `? +N` when `left_out` hints did not fit.
fn bar(hints: &[Hint], step: Step, left_out: usize) -> Line<'static> {
    let mut spans = vec![Span::raw("─")];
    for (i, hint) in hints.iter().enumerate() {
        if i > 0 {
            spans.push(Span::raw(step.sep));
        }
        let (key, label) = if step.short {
            (hint.short_key, hint.short)
        } else {
            (hint.key, hint.label)
        };
        spans.push(Span::styled(key_text(key, step), KEY_STYLE));
        spans.push(Span::raw(" "));
        spans.push(Span::styled(label, hint.style));
    }
    if left_out > 0 {
        spans.push(Span::raw(step.sep));
        spans.push(Span::styled(key_text("?", step), KEY_STYLE));
        spans.push(Span::styled(format!(" +{left_out}"), LABEL_STYLE));
    }
    spans.push(Span::raw("─"));
    Line::from(spans)
}

/// The roomiest bar that fits in `max_width` columns. Only past the tightest
/// step are hints dropped, from the end (put the important keys first); the
/// first one is always kept.
pub fn fit(hints: &[Hint], max_width: usize) -> Line<'static> {
    for step in STEPS {
        let line = bar(hints, step, 0);
        if line.width() <= max_width {
            return line;
        }
    }
    for count in (2..hints.len()).rev() {
        let line = bar(
            hints.get(..count).unwrap_or(hints),
            TIGHT,
            hints.len() - count,
        );
        if line.width() <= max_width {
            return line;
        }
    }
    let first = hints.get(..1).unwrap_or(hints);
    bar(first, TIGHT, hints.len().saturating_sub(1))
}

#[cfg(test)]
#[path = "../tests/unit/hint_fit.rs"]
mod tests;
