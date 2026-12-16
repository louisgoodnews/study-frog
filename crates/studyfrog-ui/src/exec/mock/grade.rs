//! Marks the answers of a mock exam against its keys, with the model when one is given.

use studyfrog_agent::provider::Provider;
use studyfrog_rehearsal::curriculum_build::AnswerKey;
use studyfrog_rehearsal::exam_answer::ExamAnswer;
use studyfrog_rehearsal::mock_exam::MockExam;

use super::model::model_call;
use crate::exec::Worker;
use crate::msg::Msg;
use crate::setup::mock_exam::MockExamMsg;
use crate::setup::mock_exam::grading::grade_with;

/// Grades the answers against the keys and returns the graded message.
pub(super) fn grade_exam(
    w: &Worker,
    exam: &MockExam,
    keys: &[AnswerKey],
    answers: &[ExamAnswer],
    provider: &Provider,
    now_ns: i64,
) -> Msg {
    let now_ms = now_ns / 1_000_000;
    let mut ask_model = |system: &str, user: &str| model_call(w, provider, now_ms, system, user);
    let graded = grade_with(exam, keys, answers, Some(&mut ask_model));
    Msg::MockExam(MockExamMsg::Graded(graded))
}
