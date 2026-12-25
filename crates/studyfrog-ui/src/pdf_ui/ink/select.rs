//! Marquee stroke selection on the open PDF page: preview rectangle, hit-testing and pruning.

use studyfrog_config::pdf_ink::{InkPoint, Stroke};

use super::super::{ERASE_REACH, near};
use crate::effect::Effect;
use crate::pdf_types::PdfView;
use crate::state::State;

/// Updates the live marquee selection preview rectangle in page points.
pub(super) fn preview(state: &mut State, rect: Option<[f32; 4]>) -> Vec<Effect> {
    if let Some(v) = state.pdf.as_mut() {
        v.ink_select_rect = rect;
    }
    Vec::new()
}

/// Selects all strokes on the current page intersecting `[x0, y0, x1, y1]` and clears the preview.
pub(super) fn rect(state: &mut State, x0: f32, y0: f32, x1: f32, y1: f32) -> Vec<Effect> {
    let Some(view) = state.pdf.as_mut() else {
        return Vec::new();
    };
    let bounds = [x0.min(x1), y0.min(y1), x0.max(x1), y0.max(y1)];
    view.ink_select_rect = None;
    let is_click = (bounds[2] - bounds[0]).abs() < 1.0 && (bounds[3] - bounds[1]).abs() < 1.0;
    view.selected_strokes = view
        .ink
        .iter()
        .filter(|s| s.page == view.page)
        .filter(|s| {
            if is_click {
                near(s, bounds[0], bounds[1], ERASE_REACH + s.width / 2.0)
            } else {
                intersects_rect(s, bounds)
            }
        })
        .map(|s| s.id)
        .collect();
    Vec::new()
}

/// Drops selected stroke IDs that no longer exist on the current page.
pub(super) fn prune(view: &mut PdfView) {
    let page = view.page;
    let ink = &view.ink;
    view.selected_strokes
        .retain(|id| ink.iter().any(|s| s.id == *id && s.page == page));
}

/// Whether a stroke intersects the axis-aligned rectangle `[lo_x, lo_y, hi_x, hi_y]`.
fn intersects_rect(stroke: &Stroke, b: [f32; 4]) -> bool {
    let in_box = |p: &InkPoint| p.x >= b[0] && p.x <= b[2] && p.y >= b[1] && p.y <= b[3];
    match stroke.points.as_slice() {
        [] => false,
        [only] => in_box(only),
        points => points
            .windows(2)
            .any(|w| segment_intersects((w[0].x, w[0].y), (w[1].x, w[1].y), b)),
    }
}

/// Liang-Barsky segment-AABB intersection test for `t` in `0.0..=1.0`.
fn segment_intersects(a: (f32, f32), b: (f32, f32), r: [f32; 4]) -> bool {
    let mut t0: f32 = 0.0;
    let mut t1: f32 = 1.0;
    for (p0, p1, lo, hi) in [(a.0, b.0, r[0], r[2]), (a.1, b.1, r[1], r[3])] {
        let d = p1 - p0;
        if d.abs() < f32::EPSILON {
            if p0 < lo || p0 > hi {
                return false;
            }
            continue;
        }
        let u0 = (lo - p0) / d;
        let u1 = (hi - p0) / d;
        t0 = t0.max(u0.min(u1));
        t1 = t1.min(u0.max(u1));
        if t0 > t1 {
            return false;
        }
    }
    true
}
