//! The mock exam panel's state changes, applied in place: the generated exam, the answers, the timer, the grading and
//! the answer key. The messages that open a file or a dialog, and the finish, stay in `mock_exam.rs`.

use super::answer;
use super::format_modal;
use super::{MockExamMsg, MockExamUi, grading, save};
use crate::effect::Effect;
use crate::state::State;

/// Replaces the open exam's panel state with `f` of it. Does nothing when no exam is open.
pub(super) fn edit(state: &mut State, f: impl FnOnce(MockExamUi) -> MockExamUi) {
    if let Some(ui) = state.rehearse.mock.take() {
        state.rehearse.mock = Some(f(ui));
    }
}

/// Stores a generated mock exam with blank answers, or the error when generation failed.
fn generated(
    state: &mut State,
    result: Result<Box<studyfrog_service::exam_gen::Generated>, String>,
) {
    edit(state, |ui| match result {
        Ok(g) => {
            let answers = answer::init_answers(&g.exam);
            MockExamUi {
                loading: false,
                result: Some(g),
                error: None,
                slides: None,
                answers,
                ..ui
            }
        }
        Err(e) => MockExamUi {
            loading: false,
            error: Some(e),
            ..ui
        },
    });
}

/// Applies one mock exam message to the state in place and returns its effects. The messages that open a file or a
/// dialog, and the finish, are handled in `mock_exam.rs`.
pub(super) fn apply(state: &mut State, msg: MockExamMsg) -> Vec<Effect> {
    match msg {
        MockExamMsg::Generated(result) => generated(state, result),
        MockExamMsg::Save => return save::save(state),
        MockExamMsg::Saved(result) => return save::saved(state, result),
        MockExamMsg::FormatModal(m) => return format_modal::apply(state, m),
        MockExamMsg::Start => {
            let now = state.now;
            edit(state, |ui| MockExamUi {
                started: true,
                graded: None,
                started_at: Some(now),
                elapsed_sec: 0,
                locked: false,
                ..ui
            });
        }
        MockExamMsg::AnswerText(i, text) => edit(state, |ui| answer::set_text(ui, i, text)),
        MockExamMsg::AnswerGap(q_i, g_i, text) => {
            edit(state, |ui| answer::set_gap(ui, q_i, g_i, text));
        }
        MockExamMsg::AnswerSingle(q_i, opt_i) => {
            edit(state, |ui| answer::set_single(ui, q_i, opt_i));
        }
        MockExamMsg::AnswerMultiple(q_i, opt_i, on) => {
            edit(state, |ui| answer::toggle_multiple(ui, q_i, opt_i, on));
        }
        MockExamMsg::Graded(graded) => edit(state, |ui| MockExamUi {
            judging: false,
            locked: false,
            started: false,
            graded: Some(graded),
            ..ui
        }),
        MockExamMsg::SetPassMark(pct) => edit(state, |ui| MockExamUi {
            pass_mark: Some(grading::clamp_pass_mark(pct)),
            ..ui
        }),
        MockExamMsg::ToggleAnswers => edit(state, |ui| MockExamUi {
            show_answers: !ui.show_answers,
            ..ui
        }),
        MockExamMsg::Close => state.rehearse.mock = None,
        _ => {}
    }
    Vec::new()
}
