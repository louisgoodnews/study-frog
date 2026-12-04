//! Pictures and snapshots of a PDF page, kept with a note made from it. Works on the state in place.

use studyfrog_pdf::render::PageRect;

use crate::effect::Effect;
use crate::pdf_types::PdfEffect;
use crate::pdf_ui::fail;
use crate::state::{Notice, NoticeKind, State};

fn info(state: &mut State, text: String) {
    state.notice = Some(Notice {
        kind: NoticeKind::Info,
        text,
    });
}

/// Asks the worker to save the pictures of the open page.
pub(crate) fn ask_pictures(state: &State) -> Vec<Effect> {
    state.pdf.as_ref().map_or_else(Vec::new, |view| {
        vec![Effect::Pdf(PdfEffect::SavePictures {
            path: view.path.clone(),
            page: view.page,
        })]
    })
}

/// Adds the saved paths to the note's pictures, leaving out those already there.
pub(crate) fn add_pictures(state: &mut State, mut paths: Vec<String>) {
    if let Some(v) = state.pdf.as_mut() {
        v.mark_to_delete = None;
        let all = &mut v.extract.pictures;
        paths.retain(|p| !all.contains(p));
        all.extend(paths);
    }
}

pub(crate) fn pictures_saved(
    state: &mut State,
    result: Result<Vec<String>, String>,
) -> Vec<Effect> {
    match result {
        Ok(paths) if paths.is_empty() => {
            info(state, "This page has no pictures to save.".to_owned());
            Vec::new()
        }
        Ok(paths) => {
            let text = format!("Saved {} pictures into assets.", paths.len());
            add_pictures(state, paths);
            info(state, text);
            Vec::new()
        }
        Err(e) => fail(state, format!("Could not save the pictures: {e}")),
    }
}

/// Asks the worker to save a region of the open page as a picture.
pub(crate) fn snapshot(state: &mut State, rect: PageRect) -> Vec<Effect> {
    let Some(view) = state.pdf.as_mut() else {
        return Vec::new();
    };
    view.extract.snapshot_mode = false;
    vec![Effect::Pdf(PdfEffect::SaveRegion {
        path: view.path.clone(),
        page: view.page,
        rect,
    })]
}

pub(crate) fn snapshot_saved(state: &mut State, result: Result<String, String>) -> Vec<Effect> {
    match result {
        Ok(path) => {
            add_pictures(state, vec![path.clone()]);
            info(state, format!("Saved the snapshot as {path}."));
            Vec::new()
        }
        Err(e) => fail(state, format!("Could not save the snapshot: {e}")),
    }
}
