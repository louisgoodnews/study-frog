//! Highlights and notes in the viewer: making, editing and removing them. Pure; every change asks the worker to write
//! the notes file. Works on the state in place; making a mark is in `pdf_marks_make.rs`.

use studyfrog_config::pdf_marks::MARK_COLORS;

use crate::effect::Effect;
use crate::model::ui_language::label_args;
use crate::pdf_mark_types::{MarkMsg, MarkSet};
use crate::pdf_marks_make::{highlight, place_note};
use crate::pdf_types::PdfEffect;
use crate::pdf_ui::{fail, go_to};
use crate::state::State;

/// Size of the square a note occupies, in points.
pub const NOTE_SIZE: f32 = 16.0;

/// The effect that saves the open file's marks.
pub(crate) fn save(state: &State) -> Vec<Effect> {
    state.pdf.as_ref().map_or_else(Vec::new, |view| {
        vec![Effect::Pdf(PdfEffect::SaveMarks {
            path: view.path.clone(),
            marks: view.marks.clone(),
        })]
    })
}

/// Stores the marks and their current-page positions for the open PDF, or shows the error when they could not be loaded.
fn loaded(state: &mut State, path: String, result: Result<Box<MarkSet>, String>) -> Vec<Effect> {
    let Some(view) = state.pdf.as_mut().filter(|v| v.path == path) else {
        return Vec::new();
    };
    match result {
        Ok(set) => {
            let (marks, marks_now) = *set;
            view.marks = marks;
            view.marks_now = marks_now;
            Vec::new()
        }
        Err(e) => fail(state, e),
    }
}

/// Changes the note of the mark with the given id and saves the marks, doing nothing when the note is unchanged.
fn edit(state: &mut State, id: u32, note: String) -> Vec<Effect> {
    let Some(view) = state.pdf.as_mut() else {
        return Vec::new();
    };
    match view.marks.iter_mut().find(|m| m.id == id) {
        Some(m) if m.note != note => m.note = note,
        _ => return Vec::new(),
    }
    save(state)
}

/// Show or clear the delete confirmation of a mark. Nothing is saved for this.
fn set_pending(state: &mut State, id: Option<u32>) -> Vec<Effect> {
    if let Some(v) = state.pdf.as_mut() {
        v.mark_to_delete = id;
    }
    Vec::new()
}

/// Removes the mark with the given id together with its current-page entry, then saves the marks.
fn delete(state: &mut State, id: u32) -> Vec<Effect> {
    let Some(view) = state.pdf.as_mut() else {
        return Vec::new();
    };
    let Some(at) = view.marks.iter().position(|m| m.id == id) else {
        return Vec::new();
    };
    view.mark_to_delete = None;
    view.marks.remove(at);
    if at < view.marks_now.len() {
        view.marks_now.remove(at);
    }
    save(state)
}

/// Moves the view to the page of the mark with the given id.
fn jump(state: &mut State, id: u32) -> Vec<Effect> {
    let Some(view) = state.pdf.as_ref() else {
        return Vec::new();
    };
    let at = view.marks.iter().position(|m| m.id == id);
    let page = at.and_then(|i| {
        view.marks_now
            .get(i)
            .copied()
            .flatten()
            .or(Some(view.marks[i].page))
    });
    match page {
        Some(p) => go_to(state, p),
        None => Vec::new(),
    }
}

/// Sets the colour used for new marks to the named colour, when that colour exists.
fn recolor(state: &mut State, name: String) -> Vec<Effect> {
    if let (true, Some(v)) = (
        MARK_COLORS.iter().any(|(n, _)| *n == name),
        state.pdf.as_mut(),
    ) {
        v.color = name;
    }
    Vec::new()
}

/// Switches between placing notes and not placing them, clearing any pending mark deletion.
fn toggle_note_mode(state: &mut State) -> Vec<Effect> {
    if let Some(v) = state.pdf.as_mut() {
        v.mark_to_delete = None;
        v.placing_note = !v.placing_note;
    }
    Vec::new()
}

/// Applies one mark message to the state in place and returns its effects.
pub(crate) fn apply(state: &mut State, msg: MarkMsg) -> Vec<Effect> {
    match msg {
        MarkMsg::Loaded(path, result) => loaded(state, path, result),
        MarkMsg::Saved(Ok(())) => Vec::new(),
        MarkMsg::Saved(Err(e)) => {
            let msg = label_args(&state.lang, "ui-pdf-marks-save-failed", &[("error", &e)]);
            fail(state, msg)
        }
        MarkMsg::Highlight => highlight(state),
        MarkMsg::Color(name) => recolor(state, name),
        MarkMsg::ToggleNoteMode => toggle_note_mode(state),
        MarkMsg::PlaceNote(x, y) => place_note(state, x, y),
        MarkMsg::EditNote(id, note) => edit(state, id, note),
        MarkMsg::AskDelete(id) => set_pending(state, Some(id)),
        MarkMsg::KeepMark => set_pending(state, None),
        MarkMsg::Delete(id) => delete(state, id),
        MarkMsg::Jump(id) => jump(state, id),
    }
}
