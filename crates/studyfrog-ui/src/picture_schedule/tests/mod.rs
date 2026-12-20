use super::*;

fn with(uris: &[&str]) -> HashSet<String> {
    uris.iter().map(|u| (*u).to_owned()).collect()
}

#[test]
fn a_cached_texture_is_ready_even_when_nothing_is_queued() {
    assert_eq!(state(Some(true), &HashSet::new(), "a"), State::Ready);
}

#[test]
fn a_cached_miss_is_failed_and_is_not_decoded_again() {
    assert_eq!(state(Some(false), &HashSet::new(), "a"), State::Failed);
}

#[test]
fn a_queued_picture_with_nothing_cached_is_loading() {
    assert_eq!(state(None, &with(&["a"]), "a"), State::Loading);
}

#[test]
fn a_picture_neither_cached_nor_queued_is_unrequested() {
    assert_eq!(state(None, &with(&["b"]), "a"), State::Unrequested);
    assert_eq!(state(None, &HashSet::new(), "a"), State::Unrequested);
}

#[test]
fn queueing_a_picture_twice_submits_it_once() {
    let mut pending = HashSet::new();
    assert!(queue(&mut pending, "a"));
    assert!(!queue(&mut pending, "a"));
    assert_eq!(state(None, &pending, "a"), State::Loading);
}

#[test]
fn a_finished_decode_leaves_the_queue_and_the_cache_decides_the_state() {
    let mut pending = HashSet::new();
    assert!(queue(&mut pending, "a"));
    finish(&mut pending, "a");
    assert_eq!(state(None, &pending, "a"), State::Unrequested);
    assert_eq!(state(Some(true), &pending, "a"), State::Ready);
}

#[test]
fn a_picture_evicted_from_the_cache_is_requested_again() {
    let mut pending = HashSet::new();
    queue(&mut pending, "a");
    finish(&mut pending, "a");
    assert_eq!(state(None, &pending, "a"), State::Unrequested);
    assert!(queue(&mut pending, "a"));
}
