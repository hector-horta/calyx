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
