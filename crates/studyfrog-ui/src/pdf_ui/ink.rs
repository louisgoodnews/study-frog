//! Strokes on the PDF page: the geometry used to write and erase them. Pure. The state changes are applied in place
//! in `pdf_ui/ink/apply.rs`; every change asks the worker to write the ink file beside the PDF.

use studyfrog_config::pdf_ink::{InkPoint, Stroke};

pub(crate) mod apply;

/// How far from a stroke's line, in points beyond half its width, a click still erases it.
const ERASE_REACH: f32 = 4.0;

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
