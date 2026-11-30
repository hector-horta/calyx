use super::*;

#[test]
fn every_preset_has_a_unique_id_and_sane_gains() {
    let mut ids: Vec<_> = PRESETS.iter().map(|p| p.id).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), PRESETS.len());
    for p in &PRESETS {
        assert!(p.gains.iter().all(|g| g.abs() <= 12.0), "{}", p.id);
    }
}

#[test]
fn flat_comes_first_and_is_the_fallback() {
    assert!(PRESETS[0].is_flat());
    assert_eq!(find("no-such-preset").id, "flat");
    assert_eq!(find("urbano").name(Language::Es), "Urbano");
    assert_eq!(find("hiphop").name(Language::En), "Hip-hop");
    assert!(!find("rock").is_flat());
}
