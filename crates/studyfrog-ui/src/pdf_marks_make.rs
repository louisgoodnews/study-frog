//! Making a highlight from the selected words, or a note at a point of the page. Pure; works on the state in place.

use studyfrog_config::pdf_marks::{MarkKind, MarkRect, PdfMark, next_mark_id};

use crate::effect::Effect;
use crate::pdf_marks_ui::{NOTE_SIZE, save};
use crate::pdf_select::{line_rects, selected_text};
use crate::pdf_types::Side;
use crate::state::State;

/// Adds the mark to the open file's marks, shows the notes, and returns the effects that save them.
fn add(state: &mut State, mark: PdfMark) -> Vec<Effect> {
    let Some(view) = state.pdf.as_mut() else {
        return Vec::new();
    };
    view.marks_now.push(Some(mark.page));
    view.marks.push(mark);
    view.side = Side::Notes;
    save(state)
}

/// Turns the selected words into a highlight.
pub(crate) fn highlight(state: &mut State) -> Vec<Effect> {
    let Some(view) = state.pdf.as_mut() else {
        return Vec::new();
    };
    let Some(text) = view.text.clone().filter(|_| !view.selection.is_empty()) else {
        return Vec::new();
    };
    let mark = PdfMark {
        id: next_mark_id(&view.marks),
        page: view.page,
        kind: MarkKind::Highlight,
        color: view.color.clone(),
        rects: line_rects(&text.words, &view.selection),
        covered: selected_text(&text.words, &view.selection).replace('\n', " "),
        note: String::new(),
    };
    view.selection.clear();
    add(state, mark)
}

/// Places a note at (`x`, `y`) on the page and leaves note placement.
pub(crate) fn place_note(state: &mut State, x: f32, y: f32) -> Vec<Effect> {
    let Some(view) = state.pdf.as_mut() else {
        return Vec::new();
    };
    let mark = PdfMark {
        id: next_mark_id(&view.marks),
        page: view.page,
        kind: MarkKind::Note,
        color: view.color.clone(),
        rects: vec![MarkRect {
            x,
            y,
            width: NOTE_SIZE,
            height: NOTE_SIZE,
        }],
        covered: String::new(),
        note: String::new(),
    };
    view.placing_note = false;
    add(state, mark)
}
