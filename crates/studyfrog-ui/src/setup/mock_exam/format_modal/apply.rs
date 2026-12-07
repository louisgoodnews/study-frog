//! The format dialog's edits to the mix, applied in place. Confirm is handled by `confirm.rs`.

use studyfrog_rehearsal::exam_format::{
    ExamItemFormat, MixMode, default_format_mix, format_index, resolved_mix_total,
    validate_format_mix,
};

use super::confirm::confirm;
use super::{FormatModalMsg, MockExamFormatModal, put_modal};
use crate::effect::Effect;
use crate::modal_types::Modal;
use crate::state::State;

/// Applies one format dialog message to the open format dialog in place and returns its effects. Does nothing when
/// another dialog is open.
pub(in crate::setup::mock_exam) fn apply(state: &mut State, msg: FormatModalMsg) -> Vec<Effect> {
    let mut modal = match state.modal.take() {
        Some(Modal::MockExamFormat(modal)) => *modal,
        other => {
            state.modal = other;
            return Vec::new();
        }
    };
    match msg {
        FormatModalMsg::Confirm => confirm(state, modal),
        other => {
            edit(&mut modal, other);
            put_modal(state, modal);
            Vec::new()
        }
    }
}

/// Changes the mix or the total as `msg` asks and re-checks it. Confirm never reaches here.
fn edit(modal: &mut MockExamFormatModal, msg: FormatModalMsg) {
    match msg {
        FormatModalMsg::ToggleFormat(fmt, on) => toggle(modal, fmt, on),
        FormatModalMsg::SetValue(fmt, val) => {
            modal.mix.formats[format_index(fmt)].value = val.min(50);
        }
        FormatModalMsg::StepValue(fmt, delta) => {
            let cur = modal.mix.formats[format_index(fmt)].value as isize;
            modal.mix.formats[format_index(fmt)].value = (cur + delta).clamp(0, 50) as usize;
        }
        FormatModalMsg::SetMode(mode) => set_mode(modal, mode),
        FormatModalMsg::SetTotal(total) => modal.mix.total_questions = total.min(50),
        FormatModalMsg::StepTotal(delta) => {
            let cur = modal.mix.total_questions as isize;
            modal.mix.total_questions = (cur + delta).clamp(1, 50) as usize;
        }
        FormatModalMsg::ResetDefaults => modal.mix = default_format_mix(),
        FormatModalMsg::Confirm => return,
    }
    modal.error = validate_format_mix(&modal.mix).err();
}

/// Turns a format row on or off. Turning one on from zero sets it to one.
fn toggle(modal: &mut MockExamFormatModal, fmt: ExamItemFormat, on: bool) {
    let slot = &mut modal.mix.formats[format_index(fmt)];
    slot.enabled = on;
    if on && slot.value == 0 {
        slot.value = 1;
    }
}

/// Switches between weights and counts. The total is copied from the counts when switching to counts.
fn set_mode(modal: &mut MockExamFormatModal, mode: MixMode) {
    if modal.mix.mode == mode {
        return;
    }
    if mode == MixMode::Counts {
        modal.mix.total_questions = resolved_mix_total(&modal.mix);
    }
    modal.mix.mode = mode;
}
