//! Finishing a stroke: turns the drawn points into a stored stroke and asks for the ink file to be saved.

use super::save;
use crate::effect::Effect;
use crate::pdf_ui::fail;
use crate::pdf_ui::ink_types::{InkMode, InkMsg};
use crate::state::State;
use std::mem;
use std::sync::Arc;
use studyfrog_config::pdf_ink::{
    DEFAULT_INK_COLOR, DEFAULT_INK_WIDTH, MAX_STROKES, MAX_STROKES_PER_PAGE, Stroke,
};
use studyfrog_config::pdf_ink_pointer::PointerKind;

/// Finishes the drawn stroke: stores it on the page, or reports why it cannot be kept.
/// Completes the drawn stroke and saves the ink. Fails with a notice when the page or the file is full.
pub(super) fn finish(state: &mut State, pointer: Option<PointerKind>) -> Vec<Effect> {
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
