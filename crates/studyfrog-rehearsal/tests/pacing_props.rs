#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Countdown run time: the time a run used, read from its events, and countdowns that end once under any input.

mod common;

use common::{go, session};
use proptest::prelude::*;
use studyfrog_core::event::EventKind;
use studyfrog_core::pacing::Pacing;
use studyfrog_core::plan::{RunPlan, plan_sequential};
use studyfrog_core::review::Rating::Good;
use studyfrog_core::run::RunMode;
use studyfrog_rehearsal::input::Action;
use studyfrog_rehearsal::pacing::run_active_ms;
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
fn the_time_a_run_used_is_read_from_its_events_without_the_time_paused() {
    let mut s = countdown(&[1, 2, 3]);
    let mut log = go(&mut s, 0, Action::Start).events;
    log.extend(go(&mut s, 10_000, Action::Pause).events);
    log.extend(go(&mut s, 40_000, Action::Resume).events);
    log.extend(go(&mut s, 45_000, Action::Flip).events);
    log.extend(go(&mut s, 50_000, Action::Rate(Good)).events);
    assert_eq!(run_active_ms(&log), 20_000);
    assert_eq!(run_active_ms(&[]), 0);
    log.extend(go(&mut s, 55_000, Action::Pause).events);
    assert_eq!(
        run_active_ms(&log),
        25_000,
        "a pause that never ended counts up to the last event"
    );
}

proptest! {
    #[test]
    fn a_countdown_ends_once_never_rates_after_the_end_and_has_used_at_least_its_limit(
        steps in proptest::collection::vec((0_u32..30_000, 0_u8..8), 1..60),
    ) {
        let mut s = countdown(&[1, 2, 3, 4, 5, 6, 7, 8]);
        let mut log = go(&mut s, 0, Action::Start).events;
        let mut t = 0;
        for (dt, kind) in steps {
            t += dt;
            let action = match kind {
                0 => Action::Flip,
                1 => Action::Skip,
                2 => Action::Rate(Good),
                3 | 4 => Action::Tick,
                5 => Action::Pause,
                6 => Action::Resume,
                _ => Action::Tick,
            };
            if let Ok(out) = step(&mut s, common::at(t, action)) {
                log.extend(out.events);
            }
        }
        let time_ups = log.iter().filter(|e| e.kind == EventKind::TimeUp).count();
        prop_assert!(time_ups <= 1);
        if let Some(at) = log.iter().position(|e| e.kind == EventKind::TimeUp) {
            prop_assert_eq!(log.len(), at + 2, "time_up and run_finished are the last two events");
            prop_assert!(run_active_ms(&log) >= 60_000, "a countdown only ends when the time is used");
        }
    }
}
