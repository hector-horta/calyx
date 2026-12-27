use super::*;

#[test]
fn sanitize_track_id_replaces_invalid_chars() {
    assert_eq!(sanitize_track_id("i.AbC-123"), "i_AbC_123");
    assert_eq!(sanitize_track_id("1440857781"), "1440857781");
}

#[test]
fn sanitize_track_id_handles_empty() {
    assert_eq!(sanitize_track_id(""), "0");
}

#[test]
fn time_passing_while_playing_is_not_a_jump() {
    assert!(!position_jumped(10_000_000, true, 1_000_000, 11_000_000));
    // A paused song stays put.
    assert!(!position_jumped(10_000_000, false, 5_000_000, 10_000_000));
}

#[test]
fn a_seek_either_way_is_a_jump() {
    assert!(position_jumped(10_000_000, true, 1_000_000, 60_000_000));
    assert!(position_jumped(60_000_000, true, 1_000_000, 0));
    // Moving while paused is a seek too.
    assert!(position_jumped(10_000_000, false, 5_000_000, 15_000_000));
}
