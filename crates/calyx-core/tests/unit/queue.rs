use super::*;

#[test]
fn random_index_reaches_every_position() {
    // Lengths that divide 100 always gave 0 with the old clock-based pick.
    for len in [2usize, 4, 10] {
        let mut seen = vec![false; len];
        for _ in 0..2_000 {
            seen[random_index(len)] = true;
        }
        assert!(seen.iter().all(|s| *s), "len {len}: {seen:?}");
    }
    assert_eq!(random_index(0), 0);
}

fn dummy_track(id: &str) -> Track {
    Track {
        id: id.to_string(),
        title: format!("Title {id}"),
        artist: format!("Artist {id}"),
        album: format!("Album {id}"),
        duration_ms: 180_000,
        storefront: "us".to_string(),
        preview_url: None,
        artwork_url: None,
        library_song_id: None,
        is_lossless: false,
        album_id: None,
    }
}

#[test]
fn test_queue_ordering() {
    let mut q = PlaybackQueue::new();
    q.enqueue_back(dummy_track("1"));
    q.enqueue_back(dummy_track("2"));
    q.enqueue_next(dummy_track("0"));

    assert_eq!(q.len(), 3);
    assert_eq!(q.peek_next().unwrap().id, "0");
    assert_eq!(q.next_track(None).unwrap().id, "0");
    assert_eq!(q.next_track(None).unwrap().id, "1");
    assert_eq!(q.next_track(None).unwrap().id, "2");
    assert!(q.is_empty());
}

#[test]
fn test_repeat_modes() {
    let mut q = PlaybackQueue::new();
    assert_eq!(q.repeat_mode(), RepeatMode::Off);
    q.toggle_repeat();
    assert_eq!(q.repeat_mode(), RepeatMode::All);
    q.toggle_repeat();
    assert_eq!(q.repeat_mode(), RepeatMode::One);

    let cur = dummy_track("current");
    let next = q.next_track(Some(cur.clone())).unwrap();
    assert_eq!(next.id, "current");
}

#[test]
fn previous_without_history_does_not_duplicate() {
    let mut q = PlaybackQueue::new();
    q.enqueue_back(dummy_track("1"));
    assert!(q.previous_track(Some(dummy_track("cur"))).is_none());
    assert_eq!(q.len(), 1);
}

#[test]
fn previous_returns_last_played() {
    let mut q = PlaybackQueue::new();
    q.enqueue_back(dummy_track("1"));
    q.enqueue_back(dummy_track("2"));
    let t1 = q.next_track(None).unwrap();
    let t2 = q.next_track(Some(t1)).unwrap();
    assert_eq!(q.previous_track(Some(t2)).unwrap().id, "1");
    assert_eq!(q.peek_next().unwrap().id, "2");
}

#[test]
fn skip_ignores_repeat_one() {
    let mut q = PlaybackQueue::new();
    q.toggle_repeat();
    q.toggle_repeat();
    q.enqueue_back(dummy_track("2"));
    assert_eq!(q.skip_track(Some(dummy_track("1"))).unwrap().id, "2");
}

#[test]
fn test_repeat_all_cycle() {
    let mut q = PlaybackQueue::new();
    q.toggle_repeat(); // All
    q.enqueue_back(dummy_track("1"));

    let t1 = q.next_track(None).unwrap();
    assert!(q.is_empty());

    let t2 = q.next_track(Some(t1)).unwrap();
    assert_eq!(t2.id, "1");
}

fn queue_of(ids: &[&str]) -> PlaybackQueue {
    let mut q = PlaybackQueue::new();
    for id in ids {
        q.enqueue_back(dummy_track(id));
    }
    q
}

#[test]
fn plan_next_is_what_the_advance_then_plays() {
    let mut q = queue_of(&["a", "b", "c"]);
    let current = dummy_track("x");
    assert_eq!(q.plan_next(Some(&current)).unwrap().id, "a");
    assert_eq!(q.next_track(Some(current)).unwrap().id, "a");
}

#[test]
fn with_shuffle_the_planned_song_is_the_one_played() {
    for _ in 0..50 {
        let mut q = queue_of(&["a", "b", "c", "d", "e"]);
        q.toggle_shuffle();
        let current = dummy_track("x");
        let planned = q.plan_next(Some(&current)).unwrap().id;
        assert_eq!(q.peek_next().unwrap().id, planned);
        // Planning again, or queueing more, keeps the pick.
        q.enqueue_back(dummy_track("f"));
        assert_eq!(q.plan_next(Some(&current)).unwrap().id, planned);
        assert_eq!(q.next_track(Some(current)).unwrap().id, planned);
    }
}

#[test]
fn plan_next_honours_repeat_one_and_repeat_all() {
    let mut q = queue_of(&["a"]);
    let current = dummy_track("x");
    q.set_repeat_mode(RepeatMode::One);
    assert_eq!(q.plan_next(Some(&current)).unwrap().id, "x");

    let mut q = PlaybackQueue::new();
    q.set_repeat_mode(RepeatMode::All);
    assert!(
        q.plan_next(Some(&current)).is_some(),
        "wraps to the history"
    );
    assert!(PlaybackQueue::new().plan_next(Some(&current)).is_none());
}

#[test]
fn every_change_bumps_the_version() {
    let mut q = queue_of(&["a", "b"]);
    let mut last = q.version();
    let mut changed = |q: &PlaybackQueue| {
        let now = q.version();
        let moved = now != last;
        last = now;
        moved
    };
    q.enqueue_next(dummy_track("c"));
    assert!(changed(&q));
    q.remove(0);
    assert!(changed(&q));
    q.toggle_shuffle();
    assert!(changed(&q));
    q.toggle_repeat();
    assert!(changed(&q));
    q.next_track(None);
    assert!(changed(&q));
    q.plan_next(None);
    assert!(!changed(&q), "planning alone changes nothing");
}
