//! Annotation mode handlers for vault pictures (EPIC-094 slice 4). Pure.

use studyfrog_service::image_marks::{Mark, Point};

use crate::effect::{Effect, EffectImport};
use crate::image_marks_ui::{MarkTool, can_add_mark, new_annotate};
use crate::state::State;

/// Starts annotation mode on `path`, clearing any active crop or resize mode.
pub fn annotate_start(state: &mut State, path: String) -> Vec<Effect> {
    state.picture_edit.crop = None;
    state.picture_edit.resize = None;
    state.picture_edit.annotate = Some(new_annotate(path));
    Vec::new()
}

/// Selects the active annotation tool and clears any in-progress draft start.
pub fn annotate_tool(state: &mut State, tool: MarkTool) -> Vec<Effect> {
    if let Some(edit) = state.picture_edit.annotate.as_mut() {
        edit.tool = tool;
        edit.draft_start = None;
    }
    Vec::new()
}

/// Updates the label text used when placing [`MarkTool::Text`] marks.
pub fn annotate_label(state: &mut State, label: String) -> Vec<Effect> {
    if let Some(edit) = state.picture_edit.annotate.as_mut() {
        edit.label_text = label;
    }
    Vec::new()
}

/// Records or clears the normalized start point of an in-progress box/arrow drag.
pub fn annotate_draft(state: &mut State, start: Option<Point>) -> Vec<Effect> {
    if let Some(edit) = state.picture_edit.annotate.as_mut() {
        edit.draft_start = start;
    }
    Vec::new()
}

/// Appends a mark when within the per-request mark limit and clears any draft start.
pub fn annotate_add(state: &mut State, mark: Mark) -> Vec<Effect> {
    if let Some(edit) = state.picture_edit.annotate.as_mut() {
        edit.draft_start = None;
        if can_add_mark(edit) {
            edit.marks.push(mark);
        }
    }
    Vec::new()
}

/// Removes the most recently added mark.
pub fn annotate_undo(state: &mut State) -> Vec<Effect> {
    if let Some(edit) = state.picture_edit.annotate.as_mut() {
        edit.draft_start = None;
        edit.marks.pop();
    }
    Vec::new()
}

/// Removes all marks from the current annotation session.
pub fn annotate_clear(state: &mut State) -> Vec<Effect> {
    if let Some(edit) = state.picture_edit.annotate.as_mut() {
        edit.draft_start = None;
        edit.marks.clear();
    }
    Vec::new()
}

/// Confirms annotations when at least one mark exists, ending the mode and queuing the effect.
pub fn annotate_confirm(state: &mut State) -> Vec<Effect> {
    let Some(edit) = state.picture_edit.annotate.as_ref() else {
        return Vec::new();
    };
    if edit.marks.is_empty() {
        return Vec::new();
    }
    let path = edit.path.clone();
    let marks = edit.marks.clone();
    state.picture_edit.annotate = None;
    vec![Effect::Import(EffectImport::AnnotatePicture(path, marks))]
}

/// Cancels annotation mode without saving.
pub fn annotate_cancel(state: &mut State) -> Vec<Effect> {
    state.picture_edit.annotate = None;
    Vec::new()
}
