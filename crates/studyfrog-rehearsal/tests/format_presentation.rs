#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! An opt-in comparison's formats in the engine (STORY-0260): an item assigned a typed format is answered by typing
//! and an item assigned flip by flipping, whatever the run's mode. Items the comparison does not list follow the mode.

use studyfrog_core::format_compare::ComparedFormat;
use studyfrog_core::plan::plan_spaced;
use studyfrog_core::run::{Run, RunMode, RunState};
use studyfrog_core::uid::Uid;
use studyfrog_rehearsal::input::{Action, Input, StepError};
use studyfrog_rehearsal::session::{Session, answered_typed, session_new};
use studyfrog_rehearsal::step::step;

fn session(mode: RunMode, formats: &[(u128, ComparedFormat)]) -> Session {
    let run = Run {
        uid: Uid(9),
        mode,
        plan: plan_spaced(),
        queue: vec![Uid(1), Uid(2), Uid(3)],
        state: RunState::Idle,
        started_at: None,
    };
    let mut s = session_new(run);
    s.formats = formats.iter().map(|(i, f)| (Uid(*i), *f)).collect();
    s
}

fn act(s: &mut Session, t_ms: u32, action: Action) -> Result<(), StepError> {
    step(s, Input { t_ms, action }).map(|_| ())
}

#[test]
fn a_typed_item_is_answered_by_typing_and_a_flipped_item_is_not() {
    let mut s = session(
        RunMode::Flip,
        &[(1, ComparedFormat::Type), (2, ComparedFormat::Flip)],
    );
    act(&mut s, 0, Action::Start).unwrap();
    assert!(answered_typed(&s, Uid(1)));
    assert!(act(&mut s, 10, Action::SubmitAnswer("an answer".into())).is_ok());
    act(
        &mut s,
        20,
        Action::Rate(studyfrog_core::review::Rating::Good),
    )
    .unwrap();

    // Item 2 is assigned flip: it is flipped, and an answer is refused.
    assert!(!answered_typed(&s, Uid(2)));
    assert_eq!(
        act(&mut s, 30, Action::SubmitAnswer("an answer".into())),
        Err(StepError::WrongMode)
    );
    act(&mut s, 40, Action::Flip).unwrap();
}

#[test]
fn an_item_the_comparison_does_not_list_follows_the_run_mode() {
    let answer = session(RunMode::Answer, &[(1, ComparedFormat::Flip)]);
    assert!(
        answered_typed(&answer, Uid(3)),
        "unlisted, in an answer run"
    );
    assert!(!answered_typed(&answer, Uid(1)), "listed as flip");

    let flip = session(RunMode::Flip, &[(1, ComparedFormat::Type)]);
    assert!(!answered_typed(&flip, Uid(3)), "unlisted, in a flip run");
    assert!(answered_typed(&flip, Uid(1)), "listed as type");
}
