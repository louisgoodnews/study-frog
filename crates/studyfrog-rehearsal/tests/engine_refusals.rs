#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The run state machine refuses bad inputs and leaves the session unchanged; empty queues and aborts.

mod common;

use common::{at, go, names, session};
use studyfrog_core::plan::plan_sequential;
use studyfrog_core::review::Rating::Good;
use studyfrog_core::run::RunMode;
use studyfrog_rehearsal::input::{Action, Input, StepError};
use studyfrog_rehearsal::session::Session;
use studyfrog_rehearsal::step::step;

#[test]
fn refused_inputs_leave_the_session_unchanged() {
    let cases: Vec<(&str, Session, Input, StepError)> = {
        let idle = session(RunMode::Flip, plan_sequential(), &[1]);
        let mut running = idle.clone();
        go(&mut running, 100, Action::Start);
        let mut revealed = running.clone();
        go(&mut revealed, 200, Action::Flip);
        let mut paused = running.clone();
        go(&mut paused, 200, Action::Pause);
        let mut ended = running.clone();
        go(&mut ended, 200, Action::Abort);
        vec![
            (
                "flip before start",
                idle.clone(),
                at(0, Action::Flip),
                StepError::NotStarted,
            ),
            (
                "start twice",
                running.clone(),
                at(300, Action::Start),
                StepError::AlreadyStarted,
            ),
            (
                "rate before reveal",
                running.clone(),
                at(300, Action::Rate(Good)),
                StepError::NotRevealed,
            ),
            (
                "flip twice",
                revealed.clone(),
                at(300, Action::Flip),
                StepError::NotAwaitingReveal,
            ),
            (
                "skip after reveal",
                revealed,
                at(300, Action::Skip),
                StepError::NotAwaitingReveal,
            ),
            (
                "resume when running",
                running.clone(),
                at(300, Action::Resume),
                StepError::NotPaused,
            ),
            (
                "answer in flip mode",
                running.clone(),
                at(300, Action::SubmitAnswer("x".into())),
                StepError::WrongMode,
            ),
            (
                "flip while paused",
                paused,
                at(300, Action::Flip),
                StepError::Paused,
            ),
            (
                "time goes back",
                running,
                at(50, Action::Pause),
                StepError::TimeWentBackwards,
            ),
            (
                "anything after abort",
                ended,
                at(300, Action::Pause),
                StepError::Ended,
            ),
        ]
    };
    for (label, mut s, input, expected) in cases {
        let before = s.clone();
        assert_eq!(step(&mut s, input), Err(expected), "{label}");
        assert_eq!(s, before, "{label}: session changed");
    }
}

#[test]
fn empty_queue_finishes_immediately_and_abort_works_from_idle() {
    let mut s = session(RunMode::Flip, plan_sequential(), &[]);
    assert_eq!(
        names(&go(&mut s, 0, Action::Start)),
        ["run_started", "run_finished"]
    );
    let mut idle = session(RunMode::Flip, plan_sequential(), &[1]);
    assert_eq!(names(&go(&mut idle, 0, Action::Abort)), ["run_aborted"]);
    assert_eq!(step(&mut idle, at(1, Action::Start)), Err(StepError::Ended));
}
