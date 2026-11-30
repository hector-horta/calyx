use super::*;
use rodio::buffer::SamplesBuffer;

fn staged(state: &StageState) -> Staged<SamplesBuffer<i16>> {
    Staged::new(
        SamplesBuffer::new(1, 8_000, vec![1i16, 2, 3]),
        state.clone(),
    )
}

#[test]
fn a_staged_song_plays_when_not_called_off() {
    let state = StageState::default();
    assert!(!state.started());
    let samples: Vec<i16> = staged(&state).collect();
    assert_eq!(samples, [1, 2, 3]);
    assert!(state.started());
}

#[test]
fn called_off_before_its_first_sample_it_ends_at_once() {
    let state = StageState::default();
    let mut source = staged(&state);
    assert!(state.cancel());
    assert_eq!(source.next(), None);
    assert_eq!(source.current_frame_len(), Some(0));
    assert!(!state.started());
}

#[test]
fn once_playing_it_can_no_longer_be_called_off() {
    let state = StageState::default();
    let mut source = staged(&state);
    assert_eq!(source.next(), Some(1));
    assert!(!state.cancel());
    assert_eq!(source.next(), Some(2));
}
