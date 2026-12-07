//! Confirming the format dialog: a valid mix closes the dialog and asks for the exam to be generated. Applied in place.

use studyfrog_rehearsal::exam_format::validate_format_mix;

use super::{MockExamFormatModal, put_modal};
use crate::effect::Effect;
use crate::setup::mock_exam::open::exam_model;
use crate::setup::mock_exam::{MockExamEffect, MockExamUi};
use crate::state::State;

/// Validates the mix. An invalid mix stays in the dialog with its error. A valid one closes the dialog, remembers the
/// mix as the session preference and returns the generation effect.
pub(super) fn confirm(state: &mut State, mut modal: MockExamFormatModal) -> Vec<Effect> {
    if let Err(e) = validate_format_mix(&modal.mix) {
        modal.error = Some(e);
        put_modal(state, modal);
        return Vec::new();
    }
    let (provider, note) = exam_model(state);
    state.modal = None;
    state.rehearse.mock_format_prefs = modal.mix.clone();
    state.rehearse.mock = Some(MockExamUi {
        folder: modal.folder,
        title: modal.title.clone(),
        loading: true,
        note,
        format_mix: modal.mix.clone(),
        ..MockExamUi::default()
    });
    vec![Effect::MockExam(MockExamEffect::Generate {
        source: modal.source,
        mix: modal.mix,
        title: modal.title,
        provider,
    })]
}
