//! Making, grading and saving a mock exam (STORY-0186, STORY-0187, STORY-0207).
//!
//! `generate` makes and lists exams, `grade` marks them, and `model` calls the model for both.

mod generate;
mod grade;
mod model;

use studyfrog_service::create::fresh_id_source;
use studyfrog_service::exam_save::save_exam;

use crate::exec::Worker;
use crate::msg::Msg;
use crate::setup::mock_exam::{MockExamEffect, MockExamMsg};

/// Runs one mock-exam effect on the worker and returns the message that reports its result.
pub fn run(w: &mut Worker, effect: MockExamEffect, now_ns: i64) -> Msg {
    match effect {
        MockExamEffect::Generate {
            source,
            mix,
            title,
            provider,
        } => generate::generate_exam(w, &source, &mix, &title, provider.as_ref(), now_ns),
        MockExamEffect::ListSlides => generate::list_slides(w, now_ns),
        MockExamEffect::Grade {
            exam,
            keys,
            answers,
            provider,
        } => grade::grade_exam(w, &exam, &keys, &answers, &provider, now_ns),
        MockExamEffect::Save {
            folder,
            title,
            exam,
            keys,
        } => {
            let done = match (
                w.session.as_mut(),
                fresh_id_source((now_ns / 1_000_000) as u64),
            ) {
                (None, _) => Err(crate::view::help::tr("ui-exec-no-vault")),
                (_, Err(e)) => Err(studyfrog_service::session::describe_service_error(&e)),
                (Some(s), Ok(_)) => save_exam(
                    s,
                    folder.as_deref(),
                    &title,
                    &exam,
                    &keys,
                    (now_ns / 1_000_000) as u64,
                )
                .map_err(|e| studyfrog_service::session::describe_service_error(&e)),
            };
            Msg::MockExam(MockExamMsg::Saved(done))
        }
    }
}
