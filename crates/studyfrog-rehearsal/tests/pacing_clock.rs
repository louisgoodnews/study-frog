#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Countdown clock edge cases: when it starts, queues that run out early, count up and ticks.

mod common;

use common::{go, names, session};
use studyfrog_core::pacing::Pacing;
use studyfrog_core::plan::{RunPlan, plan_sequential};
use studyfrog_core::review::Rating::{Again, Good};
use studyfrog_core::run::{RunMode, RunState};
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

#[test]
fn the_clock_starts_when_the_run_does_not_when_the_session_is_made() {
    let mut s = countdown(&[1]);
    go(&mut s, 10_000, Action::Start);
    assert_eq!(active_ms(&s, 10_000), 0);
    assert!(go(&mut s, 69_999, Action::Tick).events.is_empty());
    assert_eq!(
        names(&go(&mut s, 70_000, Action::Tick)),
        ["time_up", "run_finished"]
    );
}

#[test]
fn a_queue_used_up_early_finishes_normally_and_again_items_keep_coming_until_the_time_is_up() {
    let mut early = countdown(&[1]);
    go(&mut early, 0, Action::Start);
    go(&mut early, 1_000, Action::Flip);
    let out = go(&mut early, 2_000, Action::Rate(Good));
    assert_eq!(
        names(&out),
        ["item_rated", "run_finished"],
        "no time_up: the list was done"
    );

    let mut again = session(
        RunMode::Flip,
        RunPlan {
            requeue_again: true,
            ..plan(Pacing::Countdown(60))
        },
        &[1],
    );
    go(&mut again, 0, Action::Start);
    go(&mut again, 1_000, Action::Flip);
    let out = go(&mut again, 2_000, Action::Rate(Again));
    assert_eq!(
        names(&out),
        ["item_rated", "item_shown"],
        "the lapse comes back"
    );
    assert_eq!(
        names(&go(&mut again, 61_000, Action::Tick)),
        ["time_up", "run_finished"]
    );
}

#[test]
fn free_and_count_up_runs_never_time_out() {
    for pacing in [Pacing::Free, Pacing::CountUp] {
        let mut s = session(RunMode::Flip, plan(pacing), &[1, 2]);
        go(&mut s, 0, Action::Start);
        assert!(
            go(&mut s, 3_600_000, Action::Tick).events.is_empty(),
            "{pacing:?}"
        );
        assert_eq!(remaining_ms(&s, 3_600_000), None);
        assert_eq!(
            active_ms(&s, 3_600_000),
            3_600_000,
            "a count up can show its elapsed time"
        );
        assert_eq!(s.run.state, RunState::Running);
    }
}

#[test]
fn a_count_up_ends_when_the_last_item_is_completed_or_when_the_user_ends_it() {
    let mut s = session(RunMode::Flip, plan(Pacing::CountUp), &[1]);
    go(&mut s, 0, Action::Start);
    go(&mut s, 9_000, Action::Flip);
    assert_eq!(
        names(&go(&mut s, 10_000, Action::Rate(Good))),
        ["item_rated", "run_finished"]
    );
    let mut early = session(RunMode::Flip, plan(Pacing::CountUp), &[1, 2]);
    go(&mut early, 0, Action::Start);
    assert_eq!(
        names(&go(&mut early, 5_000, Action::Abort)),
        ["run_aborted"]
    );
}

#[test]
fn a_tick_needs_a_started_run() {
    let mut s = countdown(&[1]);
    assert_eq!(
        step(&mut s, common::at(0, Action::Tick)),
        Err(StepError::NotStarted)
    );
}
