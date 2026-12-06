#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Countdown and count up: the clock, the end of a countdown and what it leaves unanswered.

mod common;

use common::{go, names, session};

use studyfrog_core::event::{EventKind, RunEvent};
use studyfrog_core::pacing::Pacing;
use studyfrog_core::plan::{RunPlan, plan_sequential};
use studyfrog_core::review::Rating::Good;
use studyfrog_core::run::{RunMode, RunState};
use studyfrog_core::uid::Uid;
use studyfrog_rehearsal::input::{Action, StepError};
use studyfrog_rehearsal::pacing::{active_ms, remaining_ms};
use studyfrog_rehearsal::session::Session;
use studyfrog_rehearsal::step::step;

fn plan(pacing: Pacing) -> RunPlan {
    RunPlan {
        pacing,
        ..plan_sequential()
    }
}

fn countdown(queue: &[u128]) -> Session {
    session(RunMode::Flip, plan(Pacing::Countdown(60)), queue)
}

fn rated(events: &[RunEvent]) -> usize {
    events
        .iter()
        .filter(|e| matches!(e.kind, EventKind::ItemRated(_)))
        .count()
}

#[test]
fn a_countdown_ends_by_itself_when_the_time_is_up_and_the_open_item_is_not_answered() {
    let mut s = countdown(&[1, 2, 3]);
    go(&mut s, 0, Action::Start);
    go(&mut s, 5_000, Action::Flip);
    go(&mut s, 6_000, Action::Rate(Good));
    assert_eq!(remaining_ms(&s, 30_000), Some(30_000));
    assert!(
        go(&mut s, 59_999, Action::Tick).events.is_empty(),
        "one millisecond early changes nothing"
    );
    let out = go(&mut s, 60_000, Action::Tick);
    assert_eq!(names(&out), ["time_up", "run_finished"]);
    assert_eq!(
        out.events[0].item,
        Some(Uid(2)),
        "the item on screen is the one left unanswered"
    );
    assert_eq!(rated(&out.events), 0, "no rating, so no schedule change");
    assert_eq!(s.run.state, RunState::Finished);
    assert_eq!(
        step(&mut s, common::at(61_000, Action::Tick)),
        Err(StepError::Ended)
    );
}

#[test]
fn an_item_whose_answer_was_shown_but_not_rated_is_unanswered_too() {
    let mut s = countdown(&[1, 2]);
    go(&mut s, 0, Action::Start);
    go(&mut s, 58_000, Action::Flip);
    let out = go(&mut s, 60_500, Action::Tick);
    assert_eq!(names(&out), ["time_up", "run_finished"]);
    assert_eq!(out.events[0].item, Some(Uid(1)));
}

#[test]
fn an_input_at_or_after_the_limit_is_not_applied_the_clock_owns_that_second() {
    let mut s = countdown(&[1, 2]);
    go(&mut s, 0, Action::Start);
    go(&mut s, 59_000, Action::Flip);
    let out = go(&mut s, 60_000, Action::Rate(Good));
    assert_eq!(names(&out), ["time_up", "run_finished"]);
    assert_eq!(rated(&out.events), 0);
    let mut late = countdown(&[1]);
    go(&mut late, 0, Action::Start);
    let out = go(&mut late, 90_000, Action::Abort);
    assert_eq!(
        names(&out),
        ["time_up", "run_finished"],
        "even leaving the run is the clock's"
    );
}

#[test]
fn pausing_stops_the_clock_and_a_paused_run_never_runs_out() {
    let mut s = countdown(&[1, 2]);
    go(&mut s, 0, Action::Start);
    go(&mut s, 50_000, Action::Pause);
    assert!(
        go(&mut s, 400_000, Action::Tick).events.is_empty(),
        "ticks do nothing while paused"
    );
    assert_eq!(active_ms(&s, 400_000), 50_000);
    assert_eq!(remaining_ms(&s, 400_000), Some(10_000));
    go(&mut s, 450_000, Action::Resume);
    assert_eq!(active_ms(&s, 459_999), 59_999, "the pause is not counted");
    assert!(go(&mut s, 459_999, Action::Tick).events.is_empty());
    assert_eq!(
        names(&go(&mut s, 460_000, Action::Tick)),
        ["time_up", "run_finished"]
    );
}
