//! Tests of the exam's choice helpers (BUG-0071): the answer an exam locks for a case, the score it
//! gives, and the record effect of a stored choice score. The case fixture is the one of `super`.

use studyfrog_core::pacing::Pacing;
use studyfrog_core::plan::{ItemFilter, Order, RunPlan, ScheduleEffect, StateFilter};
use studyfrog_core::run::{Run, RunMode, RunState};
use studyfrog_core::uid::Uid;
use studyfrog_rehearsal::case_study::CaseStudyItem;
use studyfrog_rehearsal::session::{ItemPhase, session_new};
use studyfrog_service::content::ItemContent;

use super::super::exam_choice::{exam_choice_score, record_choice, submit_text};
use super::super::score_case;
use super::case;
use crate::effect::Effect;
use crate::run_state::{AnswerEffect, RunView, run_view_new};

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

/// A run view in `mode` with one item on screen (uid 2): a case when `case` is given. The ticks and the
/// typed answer are set as given.
fn view(mode: RunMode, case: Option<CaseStudyItem>, picks: &[bool], answer: &str) -> RunView {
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
    view.case_run.picks = picks.to_vec();
    view.answer = answer.to_owned();
    view
}

#[test]
fn exam_submit_locks_the_ticked_options_and_the_justification() {
    let run = view(RunMode::Exam, Some(case()), &[true, false, true], "because");
    assert_eq!(
        submit_text(&run),
        "Choice: Short screen, Self-report scale\nbecause"
    );
}

#[test]
fn exam_submit_is_empty_when_no_option_is_ticked() {
    let run = view(
        RunMode::Exam,
        Some(case()),
        &[false, false, false],
        "because",
    );
    assert_eq!(submit_text(&run), "");
}

#[test]
fn submit_outside_an_exam_returns_the_typed_answer() {
    let run = view(RunMode::Answer, Some(case()), &[true, false, true], "typed");
    assert_eq!(submit_text(&run), "typed");
}

#[test]
fn exam_choice_score_is_none_for_a_non_case_item() {
    let run = view(RunMode::Exam, None, &[], "typed");
    assert_eq!(exam_choice_score(&run), None);
}

#[test]
fn exam_choice_score_is_none_outside_an_exam() {
    let run = view(
        RunMode::Answer,
        Some(case()),
        &[true, false, false],
        "time available",
    );
    assert_eq!(exam_choice_score(&run), None);
}

#[test]
fn exam_choice_score_of_a_case_carries_the_current_item_uid() {
    let run = view(
        RunMode::Exam,
        Some(case()),
        &[true, false, false],
        "time available",
    );
    let (uid, scored) = exam_choice_score(&run).expect("a case in an exam is scored");
    assert_eq!(uid, Uid(2));
    let (expected, _) = score_case(&case(), &[true, false, false], "time available");
    assert_eq!(scored, expected);
}

#[test]
fn record_choice_returns_a_record_effect_and_stores_the_score() {
    let mut run = view(
        RunMode::Exam,
        Some(case()),
        &[true, false, false],
        "time available",
    );
    let (scored, _) = score_case(&case(), &[true, false, false], "time available");
    let effect = record_choice(&mut run, Uid(2), scored.clone());
    assert_eq!(run.scores.get(&Uid(2)), Some(&scored));
    assert_eq!(
        effect,
        Effect::Answer(AnswerEffect::Record {
            run: Uid(1),
            item: Uid(2),
            scored: Box::new(scored),
        })
    );
}
