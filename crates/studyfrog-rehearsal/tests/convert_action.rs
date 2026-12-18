#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Converting the item on screen during a run (STORY-0329): a card becomes a typed question and back, only before
//! the answer is revealed, and never in an exam.

use studyfrog_core::format_fit::FitFormat;
use studyfrog_core::plan::plan_spaced;
use studyfrog_core::run::{Run, RunMode, RunState};
use studyfrog_core::uid::Uid;
use studyfrog_rehearsal::input::{Action, Input, StepError};
use studyfrog_rehearsal::session::{Session, answered_typed, session_new};
use studyfrog_rehearsal::step::step;

fn session(mode: RunMode) -> Session {
    let run = Run {
        uid: Uid(9),
        mode,
        plan: plan_spaced(),
        queue: vec![Uid(1), Uid(2)],
        state: RunState::Idle,
        started_at: None,
    };
    session_new(run)
}

fn act(s: &mut Session, t_ms: u32, action: Action) -> Result<(), StepError> {
    step(s, Input { t_ms, action }).map(|_| ())
}

#[test]
fn a_card_converted_before_the_reveal_is_answered_by_typing() {
    let mut s = session(RunMode::Flip);
    act(&mut s, 0, Action::Start).unwrap();
    assert!(!answered_typed(&s, Uid(1)));
    act(&mut s, 10, Action::Convert(FitFormat::Question)).unwrap();
    assert!(answered_typed(&s, Uid(1)));
    assert_eq!(s.fit.get(&Uid(1)), Some(&FitFormat::Question));
    assert_eq!(s.cursor, 0, "the run stays on the same item");
}

#[test]
fn a_question_converted_back_is_flipped_again() {
    let mut s = session(RunMode::Answer);
    act(&mut s, 0, Action::Start).unwrap();
    assert!(answered_typed(&s, Uid(1)));
    act(&mut s, 10, Action::Convert(FitFormat::Card)).unwrap();
    assert!(!answered_typed(&s, Uid(1)));
    act(&mut s, 20, Action::Flip).unwrap();
}

#[test]
fn a_conversion_after_the_reveal_is_refused_and_changes_nothing() {
    let mut s = session(RunMode::Flip);
    act(&mut s, 0, Action::Start).unwrap();
    act(&mut s, 10, Action::Flip).unwrap();
    let before = s.clone();
    assert_eq!(
        act(&mut s, 20, Action::Convert(FitFormat::Question)),
        Err(StepError::NotAwaitingReveal)
    );
    assert_eq!(s, before);
}

#[test]
fn a_conversion_in_an_exam_is_refused() {
    let mut s = session(RunMode::Exam);
    act(&mut s, 0, Action::Start).unwrap();
    assert_eq!(
        act(&mut s, 10, Action::Convert(FitFormat::Question)),
        Err(StepError::NotInExam)
    );
}
