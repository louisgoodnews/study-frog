//! Writing a card or a question from a highlighted passage. Pure; works on the state in place.

use crate::effect::Effect;
use crate::model::ui_language::{label, label_args};
use crate::pdf_draft_types::{Draft, DraftKind, DraftMsg, ItemJob, ItemMade};
use crate::pdf_select::selected_text;
use crate::pdf_types::{PdfEffect, PdfView, Side};
use crate::pdf_ui::fail;
use crate::state::{Notice, NoticeKind, State};

/// Returns the note, covered text and page for a draft: from the mark with the given id, or from the selected words on the current page.
fn passage(view: &PdfView, mark: Option<u32>) -> Option<(String, String, usize)> {
    match mark {
        Some(id) => {
            let m = view.marks.iter().find(|m| m.id == id)?;
            Some((m.note.clone(), m.covered.clone(), m.page))
        }
        None => {
            let text = view.text.as_ref().filter(|_| !view.selection.is_empty())?;
            Some((
                String::new(),
                selected_text(&text.words, &view.selection).replace('\n', " "),
                view.page,
            ))
        }
    }
}

/// Opens a draft of the given kind from the selected passage or mark and shows the extract side, or reports that no passage is chosen.
fn start(state: &mut State, kind: DraftKind, mark: Option<u32>) -> Vec<Effect> {
    let Some(view) = state.pdf.as_ref() else {
        return Vec::new();
    };
    let Some((front, back, page)) = passage(view, mark) else {
        let msg = label(&state.lang, "ui-pdf-draft-need-passage").into_owned();
        return fail(state, msg);
    };
    if let Some(v) = state.pdf.as_mut() {
        v.draft = Some(Draft {
            kind,
            front,
            back,
            page,
            busy: false,
        });
        v.side = Side::Extract;
    }
    Vec::new()
}

/// Applies a change to the open draft and clears any pending mark deletion.
fn edit(state: &mut State, f: impl FnOnce(Draft) -> Draft) -> Vec<Effect> {
    if let Some(v) = state.pdf.as_mut() {
        v.mark_to_delete = None;
        v.draft = v.draft.take().map(f);
    }
    Vec::new()
}

/// Starts making an item from the draft in the chosen stack, or reports that no stack is chosen.
fn create(state: &mut State) -> Vec<Effect> {
    let Some(view) = state.pdf.as_ref() else {
        return Vec::new();
    };
    let Some(draft) = view.draft.clone() else {
        return Vec::new();
    };
    if view.extract.folder.is_empty() {
        let msg = label(&state.lang, "ui-pdf-review-need-stack").into_owned();
        return fail(state, msg);
    }
    let job = ItemJob {
        path: view.path.clone(),
        kind: draft.kind,
        page: draft.page,
        front: draft.front.clone(),
        back: draft.back.clone(),
        folder: view.extract.folder.clone(),
    };
    if let Some(v) = state.pdf.as_mut() {
        v.draft = Some(Draft {
            busy: true,
            ..draft
        });
    }
    vec![Effect::Pdf(PdfEffect::MakeItem(job))]
}

/// Handles the outcome of making an item: on success it clears the draft and asks for sourced items, on failure it stops the busy state and shows the error.
fn made(state: &mut State, result: ItemMade) -> Vec<Effect> {
    let Some(path) = state.pdf.as_ref().map(|v| v.path.clone()) else {
        return Vec::new();
    };
    match result {
        Ok(done) => {
            let (info, made) = *done;
            let ask = crate::pdf_extract_ui::ask_sourced(&path);
            state.vault = Some(info);
            state.notice = Some(Notice {
                kind: NoticeKind::Info,
                text: label_args(&state.lang, "ui-pdf-made-item", &[("title", &made)]),
            });
            if let Some(v) = state.pdf.as_mut() {
                v.mark_to_delete = None;
                v.draft = None;
            }
            vec![ask]
        }
        Err(e) => {
            if let Some(d) = state.pdf.as_mut().and_then(|v| v.draft.as_mut()) {
                d.busy = false;
            }
            let msg = label_args(&state.lang, "ui-pdf-draft-make-failed", &[("error", &e)]);
            fail(state, msg)
        }
    }
}

/// Applies one draft message to the state in place and returns its effects.
pub(crate) fn apply(state: &mut State, msg: DraftMsg) -> Vec<Effect> {
    match msg {
        DraftMsg::Start(kind, mark) => start(state, kind, mark),
        DraftMsg::Front(t) => edit(state, |d| Draft { front: t, ..d }),
        DraftMsg::Back(t) => edit(state, |d| Draft { back: t, ..d }),
        DraftMsg::Create => create(state),
        DraftMsg::Cancel => {
            if let Some(v) = state.pdf.as_mut() {
                v.draft = None;
            }
            Vec::new()
        }
        DraftMsg::Made(r) => made(state, r),
    }
}
