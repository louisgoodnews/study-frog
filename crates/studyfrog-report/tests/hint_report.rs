#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The hint reports (STORY-0326): retention split by an opened hint, the weekly rate per stack, the most hinted
//! items, and the time until a hint was opened.

use studyfrog_core::event::{EventKind, RunEvent};
use studyfrog_core::review::Rating;
use studyfrog_core::uid::Uid;
use studyfrog_report::hint_latency::hint_samples;
use studyfrog_report::hint_report::{HintPoint, hint_use_by_stack, most_hinted, retention_by_hint};

fn point(item: u128, hinted: bool, rating: Rating, at_ms: i64) -> HintPoint {
    HintPoint {
        item: Uid(item),
        stack: Uid(7),
        at_ms,
        rating,
        elapsed_days: 1.0,
        hinted,
    }
}

const DAY_MS: i64 = 86_400_000;

#[test]
fn retention_is_split_by_whether_the_hint_was_opened() {
    let points = [
        point(1, false, Rating::Good, 0),
        point(2, true, Rating::Again, 0),
        point(3, true, Rating::Good, 0),
    ];
    let split = retention_by_hint(&points);
    let one_day = split[0];
    assert_eq!((one_day.plain.reviews, one_day.plain.recalled), (1, 1));
    assert_eq!((one_day.hinted.reviews, one_day.hinted.recalled), (2, 1));
}

#[test]
fn the_weekly_rate_counts_hinted_reviews_per_stack() {
    let points = [
        point(1, true, Rating::Good, 0),
        point(2, false, Rating::Good, DAY_MS),
        point(3, false, Rating::Easy, 8 * DAY_MS),
    ];
    let weeks = hint_use_by_stack(&points, 0);
    assert_eq!(weeks.len(), 2);
    assert_eq!((weeks[0].reviews, weeks[0].hinted), (2, 1));
    assert_eq!((weeks[1].reviews, weeks[1].hinted), (1, 0));
}

#[test]
fn most_hinted_lists_the_items_that_needed_a_hint_first() {
    let points = [
        point(1, true, Rating::Good, 0),
        point(2, true, Rating::Good, 0),
        point(2, true, Rating::Hard, DAY_MS),
        point(3, false, Rating::Easy, 0),
    ];
    let top = most_hinted(&points, 5);
    assert_eq!(top.len(), 2, "the item never hinted is left out");
    assert_eq!((top[0].item, top[0].hinted, top[0].reviews), (Uid(2), 2, 2));
    assert_eq!(most_hinted(&points, 1).len(), 1);
}

fn ev(seq: u32, t_ms: u32, item: Option<u128>, kind: EventKind) -> RunEvent {
    RunEvent {
        run: Uid(9),
        seq,
        t_ms,
        item: item.map(Uid),
        kind,
    }
}

#[test]
fn the_time_until_the_hint_was_opened_excludes_paused_time() {
    let events = [
        ev(0, 0, Some(1), EventKind::ItemShown),
        ev(1, 200, None, EventKind::RunPaused),
        ev(2, 700, None, EventKind::RunResumed),
        ev(3, 1000, Some(1), EventKind::HintOpened),
    ];
    let samples = hint_samples(&events);
    assert_eq!(samples.len(), 1);
    assert_eq!(samples[0].ms, 500);
}
