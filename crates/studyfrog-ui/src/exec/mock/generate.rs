//! Lists the slides a mock exam can draw on, and makes an exam from notes or a slide deck.

use studyfrog_agent::provider::Provider;
use studyfrog_rehearsal::exam_format::ExamFormatMix;
use studyfrog_service::exam_gen::generate_with_mix;
use studyfrog_service::exam_save::{notes_chunks, slide_chunks};
use studyfrog_service::pdfs::{index_pdfs_fully, pdf_library};

use super::model::model_call;
use crate::exec::Worker;
use crate::msg::Msg;
use crate::setup::mock_exam::{ExamSource, MockExamMsg, SlideChoice};

/// The slides of the vault's PDF library, indexed first, as choices. Each failure is a message.
pub(super) fn list_slides(w: &mut Worker, now_ns: i64) -> Msg {
    let result = match w.session.as_mut() {
        None => Err(crate::view::help::tr("ui-exec-no-vault")),
        Some(session) => index_pdfs_fully(session, now_ns)
            .and_then(|()| pdf_library(session))
            .map(|rows| {
                rows.into_iter()
                    .filter(|r| r.error.is_none())
                    .map(|r| SlideChoice {
                        title: crate::pdf_names::label(&r.path, &r.title),
                        path: r.path,
                    })
                    .collect()
            })
            .map_err(|e| studyfrog_service::session::describe_service_error(&e)),
    };
    Msg::MockExam(MockExamMsg::Slides(result))
}

/// Makes an exam from the chunks of the source, asking the model when a provider is given.
pub(super) fn generate_exam(
    w: &Worker,
    source: &ExamSource,
    mix: &ExamFormatMix,
    title: &str,
    provider: Option<&Provider>,
    now_ns: i64,
) -> Msg {
    let Some(session) = w.session.as_ref() else {
        return Msg::MockExam(MockExamMsg::Generated(Err(crate::view::help::tr(
            "ui-exec-no-vault",
        ))));
    };
    let read = match source {
        ExamSource::Notes(folder) => notes_chunks(session, folder.as_deref()),
        ExamSource::Slide(path) => slide_chunks(session, path),
    };
    let chunks = match read {
        Ok(c) => c,
        Err(e) => {
            return Msg::MockExam(MockExamMsg::Generated(Err(
                studyfrog_service::session::describe_service_error(&e),
            )));
        }
    };
    let now_ms = now_ns / 1_000_000;
    let outcome = match provider {
        Some(p) => {
            let mut ask_model = |system: &str, user: &str| model_call(w, p, now_ms, system, user);
            generate_with_mix(&chunks, mix, title, Some(&mut ask_model))
        }
        None => generate_with_mix(&chunks, mix, title, None),
    };
    Msg::MockExam(MockExamMsg::Generated(outcome.map(Box::new)))
}
