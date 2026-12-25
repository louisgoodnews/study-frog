//! The "make a note from this PDF" form in the viewer. Pure; works on the state in place. The pictures and snapshots
//! are in `pdf_extract_pictures.rs`.

use studyfrog_store::pdf_notes::SourcedItem;

use crate::effect::Effect;
use crate::model::ui_language::{label, label_args};
use crate::pdf_extract_pictures::{ask_pictures, pictures_saved, snapshot, snapshot_saved};
use crate::pdf_extract_types::{ExtractForm, ExtractMsg, Made};
use crate::pdf_select::selected_text;
use crate::pdf_types::PdfEffect;
use crate::pdf_ui::fail;
use crate::state::{Notice, NoticeKind, State};

/// The effect that lists what was made from the PDF.
pub fn ask_sourced(path: &str) -> Effect {
    Effect::Pdf(PdfEffect::LoadSourced(path.to_owned()))
}

/// Applies a change to the extract form and clears any pending mark deletion.
fn edit(state: &mut State, f: impl FnOnce(ExtractForm) -> ExtractForm) -> Vec<Effect> {
    if let Some(v) = state.pdf.as_mut() {
        v.mark_to_delete = None;
        v.extract = f(v.extract.clone());
    }
    Vec::new()
}

/// Starts making a note from the pages and optional selection in the chosen stack, or reports that a stack or selection is missing.
fn make(state: &mut State) -> Vec<Effect> {
    let Some(view) = state.pdf.as_ref() else {
        return Vec::new();
    };
    let form = view.extract.clone();
    if form.folder.is_empty() {
        let msg = label(&state.lang, "ui-pdf-extract-need-stack").into_owned();
        return fail(state, msg);
    }
    let selection = view
        .text
        .as_ref()
        .filter(|_| form.use_selection && !view.selection.is_empty())
        .map(|t| selected_text(&t.words, &view.selection));
    if form.use_selection && selection.is_none() {
        let msg = label(&state.lang, "ui-pdf-extract-need-selection").into_owned();
        return fail(state, msg);
    }
    let ask = Effect::Pdf(PdfEffect::MakeNote {
        path: view.path.clone(),
        first: view.page,
        last: form.last.unwrap_or(view.page).max(view.page),
        selection,
        folder: form.folder.clone(),
        title: form.title.clone(),
        pictures: if form.include_pictures {
            form.pictures.clone()
        } else {
            Vec::new()
        },
    });
    if let Some(v) = state.pdf.as_mut() {
        v.extract = ExtractForm { busy: true, ..form };
    }
    vec![ask]
}

/// Handles the outcome of making a note: on success it stores the vault, shows a notice and asks for sourced items, on failure it shows the error.
fn made(state: &mut State, result: Made) -> Vec<Effect> {
    let Some(path) = state.pdf.as_ref().map(|v| v.path.clone()) else {
        return Vec::new();
    };
    if let Some(v) = state.pdf.as_mut() {
        v.extract.busy = false;
    }
    match result {
        Ok(done) => {
            let (info, made) = *done;
            state.vault = Some(info);
            state.notice = Some(Notice {
                kind: NoticeKind::Info,
                text: label_args(&state.lang, "ui-pdf-extract-made-note", &[("title", &made)]),
            });
            if let Some(v) = state.pdf.as_mut() {
                v.mark_to_delete = None;
                v.extract.title = String::new();
            }
            vec![ask_sourced(&path)]
        }
        Err(e) => {
            let msg = label_args(&state.lang, "ui-pdf-extract-make-failed", &[("error", &e)]);
            fail(state, msg)
        }
    }
}

/// Stores the items sourced from the open PDF, or shows the error when sourcing failed.
fn sourced(
    state: &mut State,
    path: String,
    result: Result<Vec<SourcedItem>, String>,
) -> Vec<Effect> {
    let Some(v) = state.pdf.as_mut().filter(|v| v.path == path) else {
        return Vec::new();
    };
    match result {
        Ok(items) => {
            v.mark_to_delete = None;
            v.sourced = items;
            Vec::new()
        }
        Err(e) => fail(state, e),
    }
}

/// Applies one note-making message to the state in place and returns its effects.
pub(crate) fn apply(state: &mut State, msg: ExtractMsg) -> Vec<Effect> {
    match msg {
        ExtractMsg::Folder(f) => edit(state, |x| ExtractForm { folder: f, ..x }),
        ExtractMsg::Last(p) => edit(state, |x| ExtractForm { last: Some(p), ..x }),
        ExtractMsg::UseSelection(on) => edit(state, |x| ExtractForm {
            use_selection: on,
            ..x
        }),
        ExtractMsg::Title(t) => edit(state, |x| ExtractForm { title: t, ..x }),
        ExtractMsg::SavePictures => ask_pictures(state),
        ExtractMsg::PicturesSaved(r) => pictures_saved(state, r),
        ExtractMsg::ToggleSnapshot => edit(state, |x| ExtractForm {
            snapshot_mode: !x.snapshot_mode,
            ..x
        }),
        ExtractMsg::Snapshot(rect) => snapshot(state, rect),
        ExtractMsg::SnapshotSaved(r) => snapshot_saved(state, r),
        ExtractMsg::IncludePictures(on) => edit(state, |x| ExtractForm {
            include_pictures: on,
            ..x
        }),
        ExtractMsg::Make => make(state),
        ExtractMsg::Made(r) => made(state, r),
        ExtractMsg::Sourced(path, r) => sourced(state, path, r),
    }
}
