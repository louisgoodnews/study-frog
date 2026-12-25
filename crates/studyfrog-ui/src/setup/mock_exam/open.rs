//! Opening a mock exam (STORY-0186, STORY-0207): validates the source and opens the format selection modal.

use studyfrog_agent::provider::{Provider, may_send};

use super::format_modal::{modal_for_notes, modal_for_slide};
use super::{MockExamEffect, MockExamUi, SlideChoice, with_ui};
use crate::agent_conn::selected_provider;
use crate::effect::Effect;
use crate::modal_types::Modal;
use crate::model::ui_language::{label, label_args};
use crate::pdf_names::file_name;
use crate::setup::stack_source::{StackSource, stack_source};
use crate::state::State;

/// Validate the open stack and open the item format configuration modal.
pub fn open(state: &mut State) -> Vec<Effect> {
    let folder = match stack_source(state) {
        StackSource::Stack(f) => Some(f),
        StackSource::Inbox => None,
        StackSource::Nothing => {
            let ui = MockExamUi {
                error: Some(label(&state.lang, "games-mock-need-stack").into_owned()),
                ..MockExamUi::default()
            };
            with_ui(state, Some(ui));
            return Vec::new();
        }
    };
    let title = match &folder {
        Some(f) => label_args(&state.lang, "games-mock-title-named", &[("name", f)]),
        None => label(&state.lang, "games-mock-title-inbox").into_owned(),
    };
    let modal = modal_for_notes(folder, title, state.rehearse.mock_format_prefs.clone());
    state.modal = Some(Modal::MockExamFormat(Box::new(modal)));
    Vec::new()
}

/// Ask the vault for its lecture PDFs, to choose the one an exam is made from.
pub fn open_slides(state: &mut State) -> Vec<Effect> {
    let (_, note) = exam_model(state);
    let ui = MockExamUi {
        title: label(&state.lang, "games-mock-title-slide").into_owned(),
        loading: true,
        note,
        ..MockExamUi::default()
    };
    with_ui(state, Some(ui));
    vec![Effect::MockExam(MockExamEffect::ListSlides)]
}

/// The PDFs listed (or why they could not be). Nothing changes when the exam view was closed meanwhile.
pub fn slides_listed(state: &mut State, result: Result<Vec<SlideChoice>, String>) {
    let Some(ui) = state.rehearse.mock.clone() else {
        return;
    };
    let ui = match result {
        Ok(list) => MockExamUi {
            loading: false,
            slides: Some(list),
            ..ui
        },
        Err(e) => MockExamUi {
            loading: false,
            error: Some(e),
            ..ui
        },
    };
    with_ui(state, Some(ui));
}

/// Open the item format configuration modal for the lecture PDF at `path`.
pub fn from_slide(state: &mut State, path: String) -> Vec<Effect> {
    let title = label_args(
        &state.lang,
        "games-mock-title-named",
        &[("name", file_name(&path))],
    );
    let modal = modal_for_slide(path, title, state.rehearse.mock_format_prefs.clone());
    state.modal = Some(Modal::MockExamFormat(Box::new(modal)));
    Vec::new()
}

/// The model that writes the questions, and the note for the student when there is none.
pub fn exam_model(state: &State) -> (Option<Provider>, Option<String>) {
    match selected_provider(&state.agent) {
        None => (
            None,
            Some(label(&state.lang, "games-mock-no-model").into_owned()),
        ),
        Some(p) if may_send(&p) => (Some(p), None),
        Some(_) => (
            None,
            Some(label(&state.lang, "games-mock-remote-not-allowed").into_owned()),
        ),
    }
}
