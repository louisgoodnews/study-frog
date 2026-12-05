//! The strokes' state changes, applied in place: writing, erasing, undoing and clearing them.

use std::mem;
use std::sync::Arc;

use studyfrog_config::pdf_ink::{
    DEFAULT_INK_COLOR, DEFAULT_INK_WIDTH, InkPoint, MAX_POINTS, MAX_STROKES, MAX_STROKES_PER_PAGE,
    Stroke,
};
use studyfrog_config::pdf_ink_pointer::PointerKind;

use super::{ERASE_REACH, near};
use crate::effect::Effect;
use crate::pdf_types::{PdfEffect, PdfView};
use crate::pdf_ui::fail;
use crate::pdf_ui::ink_types::{InkMode, InkMsg};
use crate::state::State;

/// Applies one stroke message to the state in place and returns its effects.
pub(crate) fn apply(state: &mut State, msg: InkMsg) -> Vec<Effect> {
    match msg {
        InkMsg::Loaded(path, result) => loaded(state, path, result),
        InkMsg::Saved(Ok(())) => Vec::new(),
        InkMsg::Saved(Err(e)) => fail(state, format!("Could not save the ink: {e}")),
        InkMsg::SetMode(mode) => set_mode(state, mode),
        InkMsg::Point(x, y) => point(state, x, y),
        InkMsg::Finish => finish(state, None),
        InkMsg::FinishBy(pointer) => finish(state, Some(pointer)),
        InkMsg::Erase(x, y) => erase(state, x, y),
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
            Vec::new()
        }
        Err(e) => fail(state, e),
    }
}

/// Switches to `mode`, or turns ink off when `mode` is already active. Clears the unfinished stroke.
fn set_mode(state: &mut State, mode: InkMode) -> Vec<Effect> {
    if let Some(v) = state.pdf.as_mut() {
        v.ink_mode = if v.ink_mode == mode {
            InkMode::Off
        } else {
            mode
        };
        v.ink_draft.clear();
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

/// Completes the drawn stroke and saves the ink. Fails with a notice when the page or the file is full.
fn finish(state: &mut State, pointer: Option<PointerKind>) -> Vec<Effect> {
    let Some(view) = state.pdf.as_mut().filter(|v| !v.ink_draft.is_empty()) else {
        return Vec::new();
    };
    let points = mem::take(&mut view.ink_draft);
    let on_page = view.ink.iter().filter(|s| s.page == view.page).count();
    if on_page >= MAX_STROKES_PER_PAGE {
        return fail(
            state,
            format!(
                "This page already holds {MAX_STROKES_PER_PAGE} strokes, the most one page can hold. Erase some to write more."
            ),
        );
    }
    if view.ink.len() >= MAX_STROKES {
        return fail(
            state,
            format!(
                "This PDF already holds {MAX_STROKES} strokes, the most one file can hold. Erase some to write more."
            ),
        );
    }
    let id = view.ink.iter().map(|s| s.id).max().map_or(1, |m| m + 1);
    Arc::make_mut(&mut view.ink).push(Stroke {
        id,
        page: view.page,
        color: DEFAULT_INK_COLOR.to_owned(),
        width: DEFAULT_INK_WIDTH,
        points,
        pointer,
    });
    save(view)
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
    save(view)
}
