//! The strokes' state changes, applied in place: writing, erasing, undoing and clearing them.

use std::sync::Arc;

use studyfrog_config::pdf_ink::{InkPoint, MAX_POINTS, Stroke};

use super::{ERASE_REACH, near};
use crate::effect::Effect;
use crate::model::ui_language::label_args;
use crate::pdf_types::{PdfEffect, PdfView};
use crate::pdf_ui::fail;
use crate::pdf_ui::ink_types::{InkMode, InkMsg};
use crate::state::State;

/// Finishes a drawn stroke and stores it on the page.
mod finish;
#[path = "select.rs"]
mod select;
use finish::finish;

/// Applies one stroke message to the state in place and returns its effects.
pub(crate) fn apply(state: &mut State, msg: InkMsg) -> Vec<Effect> {
    match msg {
        InkMsg::Loaded(path, result) => loaded(state, path, result),
        InkMsg::Saved(Ok(())) => Vec::new(),
        InkMsg::Saved(Err(e)) => {
            let msg = label_args(&state.lang, "ui-pdf-ink-save-failed", &[("error", &e)]);
            fail(state, msg)
        }
        InkMsg::SetMode(mode) => set_mode(state, mode),
        InkMsg::Point(x, y) => point(state, x, y),
        InkMsg::Finish => finish(state, None),
        InkMsg::FinishBy(pointer) => finish(state, Some(pointer)),
        InkMsg::Erase(x, y) => erase(state, x, y),
        InkMsg::SelectPreview(rect) => select::preview(state, rect),
        InkMsg::SelectRect(x0, y0, x1, y1) => select::rect(state, x0, y0, x1, y1),
        InkMsg::Undo => undo(state),
        InkMsg::ClearPage => clear_page(state),
    }
}

/// The page count of the open PDF, or 0 while its info is not loaded.
fn pages(view: &PdfView) -> usize {
    view.info.as_ref().map_or(0, |i| i.page_count)
}

/// The effect that writes the ink file after a change.
fn save(view: &PdfView) -> Vec<Effect> {
    vec![Effect::Pdf(PdfEffect::SaveInk {
        path: view.path.clone(),
        strokes: view.ink.clone(),
        pages: pages(view),
    })]
}

/// Stores the strokes read from the ink file if it is still the open PDF. A read error becomes an error notice.
fn loaded(state: &mut State, path: String, result: Result<Vec<Stroke>, String>) -> Vec<Effect> {
    let Some(view) = state.pdf.as_mut().filter(|v| v.path == path) else {
        return Vec::new();
    };
    match result {
        Ok(strokes) => {
            view.ink = Arc::new(strokes);
            select::prune(view);
            Vec::new()
        }
        Err(e) => fail(state, e),
    }
}

/// Switches to `mode`, or turns ink off when `mode` is already active. Clears the unfinished stroke and marquee.
fn set_mode(state: &mut State, mode: InkMode) -> Vec<Effect> {
    if let Some(v) = state.pdf.as_mut() {
        v.ink_mode = if v.ink_mode == mode {
            InkMode::Off
        } else {
            mode
        };
        v.ink_draft.clear();
        v.ink_select_rect = None;
    }
    Vec::new()
}

/// Adds a point to the stroke being drawn, in write mode and while it has fewer than `MAX_POINTS` points.
fn point(state: &mut State, x: f32, y: f32) -> Vec<Effect> {
    if let Some(v) = state
        .pdf
        .as_mut()
        .filter(|v| v.ink_mode == InkMode::Write && v.ink_draft.len() < MAX_POINTS)
    {
        v.ink_draft.push(InkPoint { x, y, ms: None });
    }
    Vec::new()
}

/// In erase mode, removes the topmost stroke near (x, y) on the current page and saves the ink.
fn erase(state: &mut State, x: f32, y: f32) -> Vec<Effect> {
    let Some(view) = state.pdf.as_mut().filter(|v| v.ink_mode == InkMode::Erase) else {
        return Vec::new();
    };
    let hit = view
        .ink
        .iter()
        .rposition(|s| s.page == view.page && near(s, x, y, ERASE_REACH + s.width / 2.0));
    let Some(at) = hit else {
        return Vec::new();
    };
    Arc::make_mut(&mut view.ink).remove(at);
    select::prune(view);
    save(view)
}

/// Removes the last stroke on the current page and saves the ink.
fn undo(state: &mut State) -> Vec<Effect> {
    let Some(view) = state.pdf.as_mut() else {
        return Vec::new();
    };
    let Some(at) = view.ink.iter().rposition(|s| s.page == view.page) else {
        return Vec::new();
    };
    Arc::make_mut(&mut view.ink).remove(at);
    select::prune(view);
    save(view)
}

/// Removes every stroke on the current page and saves the ink, when there were any.
fn clear_page(state: &mut State) -> Vec<Effect> {
    let Some(view) = state.pdf.as_mut() else {
        return Vec::new();
    };
    let page = view.page;
    let before = view.ink.len();
    Arc::make_mut(&mut view.ink).retain(|s| s.page != page);
    if view.ink.len() == before {
        return Vec::new();
    }
    select::prune(view);
    save(view)
}
