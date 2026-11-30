use super::*;

fn text(line: &Line<'_>) -> String {
    line.spans.iter().map(|s| s.content.as_ref()).collect()
}

fn hints() -> [Hint; 3] {
    [
        Hint::new("a", "Encolar"),
        Hint::new("n", "A continuación").short("Después"),
        Hint::new("Espacio", "Pausa").short_key("Esp"),
    ]
}

/// The bar drawn at the width of `expected`.
fn at_width_of(expected: &str) -> String {
    text(&fit(&hints(), expected.chars().count()))
}

#[test]
fn a_wide_box_shows_the_full_bar() {
    let full = "─[a] Encolar ── [n] A continuación ── [Espacio] Pausa─";
    assert_eq!(text(&fit(&hints(), 200)), full);
    assert_eq!(at_width_of(full), full);
}

#[test]
fn the_bar_compacts_in_steps_before_dropping_hints() {
    for step in [
        "─[a] Encolar · [n] A continuación · [Espacio] Pausa─",
        "─[a] Encolar · [n] Después · [Esp] Pausa─",
        "─a Encolar · n Después · Esp Pausa─",
    ] {
        assert_eq!(at_width_of(step), step);
    }
}

#[test]
fn dropped_hints_are_counted() {
    let two = "─a Encolar · n Después · ? +1─";
    assert_eq!(at_width_of(two), two);
    // The first hint stays even when nothing fits.
    assert_eq!(text(&fit(&hints(), 3)), "─a Encolar · ? +2─");
    assert_eq!(text(&fit(&[], 0)), "──");
}
