//! Flip times exclude pauses and carry the mark.
#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure

use super::*;

fn ev(run: u128, seq: u32, t: u32, item: Option<u128>, kind: EventKind) -> RunEvent {
    RunEvent {
        run: Uid(run),
        seq,
        t_ms: t,
        item: item.map(Uid),
        kind,
    }
}

#[test]
fn flip_times_exclude_pauses_and_carry_the_mark_whenever_it_was_given() {
    let events = [
        ev(1, 0, 0, None, EventKind::RunStarted),
        ev(1, 1, 0, Some(1), EventKind::ItemShown),
        ev(
            1,
            2,
            1_000,
            Some(1),
            EventKind::ItemMarked(Difficulty::Difficult),
        ), // before the flip
        ev(1, 3, 2_000, None, EventKind::RunPaused),
        ev(1, 4, 7_000, None, EventKind::RunResumed),
        ev(1, 5, 9_000, Some(1), EventKind::ItemFlipped),
        ev(
            1,
            6,
            9_500,
            Some(1),
            EventKind::ItemMarked(Difficulty::Medium),
        ), // after: the last one wins
        ev(1, 7, 10_000, Some(1), EventKind::ItemRated(Rating::Good)),
        ev(1, 8, 10_000, Some(2), EventKind::ItemShown),
        ev(1, 9, 10_400, Some(2), EventKind::ItemSkipped),
        ev(2, 0, 0, Some(3), EventKind::ItemShown),
        ev(2, 1, 1_500, Some(3), EventKind::AnswerSubmitted("x".into())),
    ];
    assert_eq!(
        flip_samples(&events),
        [
            FlipSample {
                item: Uid(1),
                mark: Some(Difficulty::Medium),
                ms: 4_000
            },
            FlipSample {
                item: Uid(3),
                mark: None,
                ms: 1_500
            },
        ]
    );
}
