//! Strokes on the PDF page: writing, erasing, undoing and clearing them. Pure; every change asks the worker
//! to write the ink file beside the PDF.

use std::mem;
use std::sync::Arc;

use studyfrog_config::pdf_ink::{
    DEFAULT_INK_COLOR, DEFAULT_INK_WIDTH, InkPoint, MAX_POINTS, MAX_STROKES, MAX_STROKES_PER_PAGE,
    Stroke,
};
use studyfrog_config::pdf_ink_pointer::PointerKind;

use crate::effect::Effect;
use crate::pdf_types::{PdfEffect, PdfView};
use crate::pdf_ui::ink_types::{InkMode, InkMsg};
use crate::pdf_ui::{fail_value as fail, with};
use crate::state::State;

/// How far from a stroke's line, in points beyond half its width, a click still erases it.
const ERASE_REACH: f32 = 4.0;

fn pages(view: &PdfView) -> usize {
    view.info.as_ref().map_or(0, |i| i.page_count)
}

fn changed(state: State, view: PdfView) -> (State, Vec<Effect>) {
    let effect = Effect::Pdf(PdfEffect::SaveInk {
        path: view.path.clone(),
        strokes: view.ink.clone(),
        pages: pages(&view),
    });
    (with(state, view), vec![effect])
}

fn loaded(state: State, path: String, result: Result<Vec<Stroke>, String>) -> (State, Vec<Effect>) {
    let Some(view) = state.pdf.clone().filter(|v| v.path == path) else {
        return (state, Vec::new());
    };
    match result {
        Ok(strokes) => (
            with(
                state,
                PdfView {
                    ink: Arc::new(strokes),
                    ..view
                },
            ),
            Vec::new(),
        ),
        Err(e) => fail(state, e),
    }
}

fn set_mode(state: State, mode: InkMode) -> (State, Vec<Effect>) {
    let Some(view) = state.pdf.clone() else {
        return (state, Vec::new());
    };
    let next = if view.ink_mode == mode {
        InkMode::Off
    } else {
        mode
    };
    let view = PdfView {
        ink_mode: next,
        ink_draft: Vec::new(),
        ..view
    };
    (with(state, view), Vec::new())
}

fn point(state: State, x: f32, y: f32) -> (State, Vec<Effect>) {
    let Some(mut view) = state
        .pdf
        .clone()
        .filter(|v| v.ink_mode == InkMode::Write && v.ink_draft.len() < MAX_POINTS)
    else {
        return (state, Vec::new());
    };
    view.ink_draft.push(InkPoint { x, y, ms: None });
    (with(state, view), Vec::new())
}

fn finish(state: State, pointer: Option<PointerKind>) -> (State, Vec<Effect>) {
    let Some(mut view) = state.pdf.clone().filter(|v| !v.ink_draft.is_empty()) else {
        return (state, Vec::new());
    };
    let points = mem::take(&mut view.ink_draft);
    let on_page = view.ink.iter().filter(|s| s.page == view.page).count();
    if on_page >= MAX_STROKES_PER_PAGE {
        return fail(
            with(state, view),
            format!(
                "This page already holds {MAX_STROKES_PER_PAGE} strokes, the most one page can hold. Erase some to write more."
            ),
        );
    }
    if view.ink.len() >= MAX_STROKES {
        return fail(
            with(state, view),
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
    changed(state, view)
}

fn erase(state: State, x: f32, y: f32) -> (State, Vec<Effect>) {
    let Some(mut view) = state.pdf.clone().filter(|v| v.ink_mode == InkMode::Erase) else {
        return (state, Vec::new());
    };
    let hit = view
        .ink
        .iter()
        .rposition(|s| s.page == view.page && near(s, x, y, ERASE_REACH + s.width / 2.0));
    let Some(at) = hit else {
        return (state, Vec::new());
    };
    Arc::make_mut(&mut view.ink).remove(at);
    changed(state, view)
}

fn undo(state: State) -> (State, Vec<Effect>) {
    let Some(mut view) = state.pdf.clone() else {
        return (state, Vec::new());
    };
    let Some(at) = view.ink.iter().rposition(|s| s.page == view.page) else {
        return (state, Vec::new());
    };
    Arc::make_mut(&mut view.ink).remove(at);
    changed(state, view)
}

fn clear_page(state: State) -> (State, Vec<Effect>) {
    let Some(mut view) = state.pdf.clone() else {
        return (state, Vec::new());
    };
    let page = view.page;
    let before = view.ink.len();
    Arc::make_mut(&mut view.ink).retain(|s| s.page != page);
    if view.ink.len() == before {
        return (state, Vec::new());
    }
    changed(state, view)
}

/// Handle the messages about strokes.
pub fn update(state: State, msg: InkMsg) -> (State, Vec<Effect>) {
    match msg {
        InkMsg::Loaded(path, result) => loaded(state, path, result),
        InkMsg::Saved(Ok(())) => (state, Vec::new()),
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

/// Distance test for one segment: does `p` lie within `reach` of the segment from `a` to `b`?
fn reaches(a: (f32, f32), b: (f32, f32), p: (f32, f32), reach: f32) -> bool {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let len2 = dx * dx + dy * dy;
    let t = if len2 == 0.0 {
        0.0
    } else {
        (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / len2).clamp(0.0, 1.0)
    };
    let (ex, ey) = (p.0 - (a.0 + t * dx), p.1 - (a.1 + t * dy));
    ex * ex + ey * ey <= reach * reach
}

/// Whether the point (`x`, `y`) lies within `reach` points of the stroke's line.
pub fn near(stroke: &Stroke, x: f32, y: f32, reach: f32) -> bool {
    let p = (x, y);
    let xy = |q: &InkPoint| (q.x, q.y);
    match stroke.points.as_slice() {
        [only] => reaches(xy(only), xy(only), p, reach),
        points => points
            .windows(2)
            .any(|w| reaches(xy(&w[0]), xy(&w[1]), p, reach)),
    }
}

/// Where a page point is on the screen: the page's top left at `origin` (logical pixels), `logical`
/// pixels per point. Strokes are stored in points, so this is the only place a zoom enters.
pub fn to_screen(page: (f32, f32), origin: (f32, f32), logical: f32) -> (f32, f32) {
    (origin.0 + page.0 * logical, origin.1 + page.1 * logical)
}

/// The page point under a screen position, the inverse of [`to_screen`].
pub fn to_page(screen: (f32, f32), origin: (f32, f32), logical: f32) -> (f32, f32) {
    (
        (screen.0 - origin.0) / logical,
        (screen.1 - origin.1) / logical,
    )
}
