#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Opening the hint of the item on screen (STORY-0326): one event per item step, before the reveal only, never in
//! an exam, and a rating given after it saves one step lower (DEC-0056).

use studyfrog_core::event::EventKind;
use studyfrog_core::plan::plan_spaced;
use studyfrog_core::review::Rating;
use studyfrog_core::run::{Run, RunMode, RunState};
use studyfrog_core::uid::Uid;
use studyfrog_rehearsal::input::{Action, Input, StepError, StepOutput};
use studyfrog_rehearsal::session::{Session, session_new};
use studyfrog_rehearsal::step::step;

fn session(mode: RunMode) -> Session {
    session_new(Run {
        uid: Uid(9),
        mode,
        plan: plan_spaced(),
        queue: vec![Uid(1), Uid(2)],
        state: RunState::Idle,
        started_at: None,
    })
}

fn act(s: &mut Session, t_ms: u32, action: Action) -> Result<StepOutput, StepError> {
    step(s, Input { t_ms, action })
}

fn hints_in(out: &StepOutput) -> usize {
    out.events
        .iter()
        .filter(|e| e.kind == EventKind::HintOpened)
        .count()
}

#[test]
fn opening_the_hint_records_one_event_and_a_second_opening_records_none() {
    let mut s = session(RunMode::Flip);
    act(&mut s, 0, Action::Start).unwrap();
    let first = act(&mut s, 10, Action::OpenHint).unwrap();
    assert_eq!(hints_in(&first), 1);
    assert_eq!(first.events[0].item, Some(Uid(1)));
    let again = act(&mut s, 20, Action::OpenHint).unwrap();
    assert!(
        again.events.is_empty(),
        "a second opening in the same step records nothing"
    );
}

#[test]
fn a_rating_after_an_opened_hint_saves_one_step_lower() {
    let mut s = session(RunMode::Flip);
    act(&mut s, 0, Action::Start).unwrap();
    act(&mut s, 10, Action::OpenHint).unwrap();
    act(&mut s, 20, Action::Flip).unwrap();
    let out = act(&mut s, 30, Action::Rate(Rating::Good)).unwrap();
    assert_eq!(out.saved_rating, Some(Rating::Hard));
    assert!(
        out.events
            .iter()
            .any(|e| e.kind == EventKind::ItemRated(Rating::Good))
    );
}

#[test]
fn a_rating_without_a_hint_is_saved_as_pressed() {
    let mut s = session(RunMode::Flip);
    act(&mut s, 0, Action::Start).unwrap();
    act(&mut s, 10, Action::Flip).unwrap();
    let out = act(&mut s, 20, Action::Rate(Rating::Good)).unwrap();
    assert_eq!(out.saved_rating, None);
}

#[test]
fn the_hint_flag_resets_for_the_next_item() {
    let mut s = session(RunMode::Flip);
    act(&mut s, 0, Action::Start).unwrap();
    act(&mut s, 10, Action::OpenHint).unwrap();
    act(&mut s, 20, Action::Flip).unwrap();
    act(&mut s, 30, Action::Rate(Rating::Easy)).unwrap();
    let out = act(&mut s, 40, Action::OpenHint).unwrap();
    assert_eq!(hints_in(&out), 1, "the second item has its own hint event");
}

#[test]
fn a_hint_opened_after_the_reveal_is_refused_and_changes_nothing() {
    let mut s = session(RunMode::Flip);
    act(&mut s, 0, Action::Start).unwrap();
    act(&mut s, 10, Action::Flip).unwrap();
    let before = s.clone();
    assert_eq!(
        act(&mut s, 20, Action::OpenHint),
        Err(StepError::HintAfterReveal)
    );
    assert_eq!(s, before);
}

#[test]
fn an_exam_offers_no_hint() {
    let mut s = session(RunMode::Exam);
    act(&mut s, 0, Action::Start).unwrap();
    let before = s.clone();
    assert_eq!(act(&mut s, 10, Action::OpenHint), Err(StepError::NotInExam));
    assert_eq!(s, before);
}
