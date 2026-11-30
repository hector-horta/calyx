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
