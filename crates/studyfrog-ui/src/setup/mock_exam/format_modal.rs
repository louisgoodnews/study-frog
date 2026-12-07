//! Session modal for selecting mock-exam item formats and mix before generation (STORY-0207). Pure.
//! The messages are applied in place by `apply.rs`; Confirm is in `confirm.rs`.

use studyfrog_rehearsal::exam_format::{
    ExamFormatMix, ExamItemFormat, MixMode, validate_format_mix,
};

use super::ExamSource;
use crate::modal_types::Modal;
use crate::state::State;

mod apply;
mod confirm;

pub(super) use apply::apply;

/// Configuration dialog state before generating a mock exam.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MockExamFormatModal {
    /// Target stack folder (for saving notes).
    pub folder: Option<String>,
    /// Notes folder or lecture PDF source.
    pub source: ExamSource,
    /// Title of the exam to generate.
    pub title: String,
    /// Active format mix being edited.
    pub mix: ExamFormatMix,
    /// Inline validation error, if any.
    pub error: Option<String>,
}

/// User actions inside the format selection modal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FormatModalMsg {
    /// Toggle a format row on or off.
    ToggleFormat(ExamItemFormat, bool),
    /// Set exact count or relative weight for one format.
    SetValue(ExamItemFormat, usize),
    /// Increment or decrement one format's count or weight.
    StepValue(ExamItemFormat, isize),
    /// Switch between proportional weights and exact counts.
    SetMode(MixMode),
    /// Set total question count (in weights mode).
    SetTotal(usize),
    /// Increment or decrement total question count (in weights mode).
    StepTotal(isize),
    /// Restore default 6-format preferences.
    ResetDefaults,
    /// Validate, remember session prefs, close modal, and start generating.
    Confirm,
}

/// Build a modal for generating an exam from stack notes.
pub fn modal_for_notes(
    folder: Option<String>,
    title: String,
    mix: ExamFormatMix,
) -> MockExamFormatModal {
    let error = validate_format_mix(&mix).err();
    MockExamFormatModal {
        folder: folder.clone(),
        source: ExamSource::Notes(folder),
        title,
        mix,
        error,
    }
}

/// Build a modal for generating an exam from a lecture PDF.
pub fn modal_for_slide(path: String, title: String, mix: ExamFormatMix) -> MockExamFormatModal {
    let error = validate_format_mix(&mix).err();
    MockExamFormatModal {
        folder: None,
        source: ExamSource::Slide(path),
        title,
        mix,
        error,
    }
}

/// Stores the modal in the state, replacing whatever dialog was open.
fn put_modal(state: &mut State, modal: MockExamFormatModal) {
    state.modal = Some(Modal::MockExamFormat(Box::new(modal)));
}
