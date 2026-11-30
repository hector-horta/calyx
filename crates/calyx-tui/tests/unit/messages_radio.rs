use super::*;

#[test]
fn every_message_reads_in_both_languages() {
    let all = [
        RadioMsg::Starting("Get Lucky"),
        RadioMsg::Playing("Get Lucky"),
        RadioMsg::NoStation("Song"),
        RadioMsg::Error("HTTP 500"),
        RadioMsg::LoadingStations,
        RadioMsg::NoStations,
        RadioMsg::StationsError("HTTP 401"),
        RadioMsg::PickVibe,
        RadioMsg::VibeStarting("gym"),
        RadioMsg::VibePlaying("gym"),
        RadioMsg::VibeNothing("gym"),
    ];
    for msg in &all {
        let (es, en) = (msg.text(Language::Es), msg.text(Language::En));
        assert!(!es.is_empty() && !en.is_empty());
        assert_ne!(es, en);
    }
    assert_eq!(RadioMsg::Error("x").tone(), Some(Tone::Error));
    assert_eq!(RadioMsg::Playing("x").tone(), Some(Tone::Result));
}
