use super::*;

fn text(line: &Line<'_>) -> String {
    line.spans.iter().map(|s| s.content.as_ref()).collect()
}

#[test]
fn hint_bar_joins_items() {
    let line = hint_bar(&[
        ("a", "Encolar", LABEL_STYLE),
        ("n", "A continuación", LABEL_STYLE),
    ]);
    assert_eq!(text(&line), "─[a] Encolar ── [n] A continuación─");
}

#[test]
fn tab_bar_joins_tabs() {
    let line = tab_bar(vec![tab("1", "Inicio", true), tab("2", "Novedades", false)]);
    assert_eq!(text(&line), "─[1] Inicio ── [2] Novedades─");
}
