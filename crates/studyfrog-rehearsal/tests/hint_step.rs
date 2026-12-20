#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! A hint opened in an earlier step of a requeued item does not count for its later rating (STORY-0326).

use studyfrog_core::event::{EventKind, RunEvent};
use studyfrog_core::review::Rating;
use studyfrog_core::uid::Uid;
use studyfrog_rehearsal::hint_step::rated_step_hinted;

fn ev(seq: u32, item: Option<Uid>, kind: EventKind) -> RunEvent {
    RunEvent {
        run: Uid(9),
        seq,
        t_ms: seq * 10,
        item,
        kind,
    }
}

const ITEM: Uid = Uid(1);

#[test]
fn a_hint_opened_in_the_rated_step_counts() {
    let events = vec![
        ev(0, Some(ITEM), EventKind::ItemShown),
        ev(1, Some(ITEM), EventKind::HintOpened),
        ev(2, Some(ITEM), EventKind::ItemRated(Rating::Good)),
    ];
    assert!(rated_step_hinted(&events, ITEM));
}

#[test]
fn a_hint_opened_in_an_earlier_step_of_a_requeued_item_does_not_count() {
    let events = vec![
        ev(0, Some(ITEM), EventKind::ItemShown),
        ev(1, Some(ITEM), EventKind::HintOpened),
        ev(2, Some(ITEM), EventKind::ItemRated(Rating::Again)),
        ev(3, Some(ITEM), EventKind::ItemShown),
        ev(4, Some(ITEM), EventKind::ItemRated(Rating::Good)),
    ];
    assert!(
        !rated_step_hinted(&events, ITEM),
        "the later Good was not hinted"
    );
}

#[test]
fn a_hint_opened_in_the_later_step_counts_for_the_later_rating_only() {
    let events = vec![
        ev(0, Some(ITEM), EventKind::ItemShown),
        ev(1, Some(ITEM), EventKind::ItemRated(Rating::Again)),
        ev(2, Some(ITEM), EventKind::ItemShown),
        ev(3, Some(ITEM), EventKind::HintOpened),
        ev(4, Some(ITEM), EventKind::ItemRated(Rating::Hard)),
    ];
    assert!(rated_step_hinted(&events, ITEM));
}

#[test]
fn an_unrated_item_and_other_items_do_not_count() {
    let other = Uid(2);
    let events = vec![
        ev(0, Some(ITEM), EventKind::ItemShown),
        ev(1, Some(ITEM), EventKind::HintOpened),
        ev(2, Some(other), EventKind::ItemRated(Rating::Good)),
    ];
    assert!(!rated_step_hinted(&events, ITEM), "ITEM was never rated");
    assert!(
        !rated_step_hinted(&events, other),
        "OTHER was rated without a hint"
    );
}
