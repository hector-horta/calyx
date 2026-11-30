use super::*;

#[test]
fn the_curve_has_one_bar_per_band_scaled_from_minus_to_plus_6_db() {
    assert_eq!(curve(&[0.0; 10]).chars().count(), 10);
    let mut gains = [0.0; 10];
    gains[0] = 6.0;
    gains[1] = -6.0;
    let bars: Vec<char> = curve(&gains).chars().collect();
    assert_eq!(bars[0], '█');
    assert_eq!(bars[1], '▁');
    assert!(
        bars[2] > bars[1] && bars[2] < bars[0],
        "0 dB sits in the middle"
    );
}

#[test]
fn every_preset_name_fits_its_column() {
    for p in &PRESETS {
        for lang in [Language::Es, Language::En] {
            assert!(p.name(lang).chars().count() <= NAME_COLS, "{}", p.id);
        }
    }
}
