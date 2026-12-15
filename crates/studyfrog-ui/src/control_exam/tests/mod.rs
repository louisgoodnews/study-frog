//! Tests of `check` for a case in an exam (BUG-0071): the choice comes before any typed answer, and a
//! submit needs an option ticked. Other items and other runs keep the plain rules.
#![allow(clippy::unwrap_used)]

use studyfrog_core::pacing::Pacing;
use studyfrog_core::plan::{ItemFilter, Order, RunPlan, ScheduleEffect, StateFilter};
use studyfrog_core::run::{Run, RunMode, RunState};
use studyfrog_core::uid::Uid;
use studyfrog_rehearsal::case_study::CaseStudyItem;
use studyfrog_rehearsal::session::{ItemPhase, session_new};
use studyfrog_service::content::ItemContent;

use super::check;
use crate::control_cmd::RehearseCmd;
use crate::run_state::run_view_new;
use crate::state::State;

fn case() -> CaseStudyItem {
    CaseStudyItem {
        vignette: "A clinic needs a screen for anxiety in its intake.".to_owned(),
        decision_prompt: "Which instrument should the clinic use?".to_owned(),
        options: vec![
            "Short screen".to_owned(),
            "Full interview".to_owned(),
            "Self-report scale".to_owned(),
        ],
        expected_choices: vec!["Short screen".to_owned()],
        rubric_criteria: vec!["addresses the time available".to_owned()],
    }
}

fn plan() -> RunPlan {
    RunPlan {
        order: Order::Sequential,
        filter: ItemFilter {
            kinds: Vec::new(),
            stacks: Vec::new(),
            tags_any: Vec::new(),
            state: StateFilter::Any,
            difficulty: None,
            familiarity_below: None,
            cloze_only: false,
        },
        effect: ScheduleEffect::PracticeOnly,
        shuffle: false,
        seed: 0,
        limit: None,
        requeue_again: false,
        pacing: Pacing::Free,
        typed_sample: None,
    }
}

/// A state whose run on screen is in `mode`, with one item on screen: a case when `case` is given.
fn state_on(mode: RunMode, case: Option<CaseStudyItem>) -> State {
    let item = Uid(2);
    let run = Run {
        uid: Uid(1),
        mode,
        plan: plan(),
        queue: vec![item],
        state: RunState::Running,
        started_at: None,
    };
    let mut session = session_new(run);
    session.phase = ItemPhase::Shown;
    let mut view = run_view_new(session, 0.0);
    view.content.insert(
        item,
        ItemContent {
            case: case.map(Box::new),
            ..Default::default()
        },
    );
    let mut state = State::default();
    state.rehearse.run = Some(view);
    state
}

#[test]
fn a_case_in_an_exam_refuses_a_typed_answer() {
    let state = state_on(RunMode::Exam, Some(case()));
    let err = check(&state, &RehearseCmd::Answer("Short screen".to_owned())).unwrap_err();
    assert!(err.contains("a case takes its choice first"), "{err}");
}

#[test]
fn an_exam_allows_a_typed_answer_on_a_non_case_item() {
    let state = state_on(RunMode::Exam, None);
    assert_eq!(
        check(&state, &RehearseCmd::Answer("A typed answer".to_owned())),
        Ok(())
    );
}

#[test]
fn a_case_outside_an_exam_is_not_refused_a_typed_answer() {
    let state = state_on(RunMode::Answer, Some(case()));
    assert_eq!(
        check(&state, &RehearseCmd::Answer("Short screen".to_owned())),
        Ok(())
    );
}

#[test]
fn a_case_in_an_exam_refuses_a_submit_with_no_option_ticked() {
    let state = state_on(RunMode::Exam, Some(case()));
    let err = check(&state, &RehearseCmd::Submit).unwrap_err();
    assert!(err.contains("the choice is empty"), "{err}");
}

#[test]
fn a_case_in_an_exam_accepts_a_submit_once_an_option_is_ticked() {
    let mut state = state_on(RunMode::Exam, Some(case()));
    if let Some(run) = state.rehearse.run.as_mut() {
        run.case_run.picks = vec![false, true, false];
    }
    assert_eq!(check(&state, &RehearseCmd::Submit), Ok(()));
}
