use super::*;

#[test]
fn the_curve_has_one_point_per_band_in_db() {
    let rock = calyx_core::eq_presets::find("rock").gains;
    let curve = points(&rock);
    assert_eq!(curve.len(), 10);
    assert_eq!(curve[0], (0.0, 4.0));
    assert_eq!(curve[9], (9.0, 4.0));
    assert!(curve.iter().all(|(_, db)| db.abs() < DB_RANGE));
}

#[test]
fn every_preset_name_fits_its_column() {
    for p in &PRESETS {
        for lang in [Language::Es, Language::En] {
            assert!(p.name(lang).chars().count() <= NAME_COLS, "{}", p.id);
        }
    }
}

#[test]
fn the_0_db_label_sits_on_the_0_db_line_at_any_height() {
    use ratatui::{Terminal, backend::TestBackend};
    for height in 8u16..=30 {
        let mut term = Terminal::new(TestBackend::new(48, height)).unwrap();
        term.draw(|f| render_curve(f, f.area(), &[0.0; 10]))
            .unwrap();
        let buf = term.backend().buffer().clone();
        let row =
            |y: u16| -> String { (0..48).map(|x| buf[(x, y)].symbol().to_string()).collect() };
        let label_row = (0..height)
            .find(|y| row(*y).contains("0 dB") && !row(*y).contains("6 dB"))
            .unwrap_or_else(|| panic!("no 0 dB label at height {height}"));
        let right_edge = row(label_row).chars().last().unwrap();
        assert_ne!(
            right_edge, ' ',
            "height {height}: the line is not on the label's row"
        );
    }
}
