//! Axis-aligned rectangles: construction, intersection and containment.

use super::Rect;

/// Creates a new rectangle with top-left origin `(x, y)` and size `(w, h)`.
pub fn new_rect(x: f64, y: f64, w: f64, h: f64) -> Rect {
    Rect { x, y, w, h }
}

/// Returns true if two axis-aligned rectangles intersect (inclusive of touching boundaries).
pub fn rect_intersects(a: &Rect, b: &Rect) -> bool {
    if a.w < 0.0 || a.h < 0.0 || b.w < 0.0 || b.h < 0.0 {
        return false;
    }
    a.x <= b.x + b.w && a.x + a.w >= b.x && a.y <= b.y + b.h && a.y + a.h >= b.y
}

/// Returns true if the rectangle contains the given 2D point (inclusive of boundaries).
pub fn rect_contains_point(r: &Rect, px: f64, py: f64) -> bool {
    if r.w < 0.0 || r.h < 0.0 {
        return false;
    }
    px >= r.x && px <= r.x + r.w && py >= r.y && py <= r.y + r.h
}

/// Returns true if `outer` completely contains `inner` (inclusive of boundaries).
pub fn rect_contains_rect(outer: &Rect, inner: &Rect) -> bool {
    if outer.w < 0.0 || outer.h < 0.0 || inner.w < 0.0 || inner.h < 0.0 {
        return false;
    }
    inner.x >= outer.x
        && inner.x + inner.w <= outer.x + outer.w
        && inner.y >= outer.y
        && inner.y + inner.h <= outer.y + outer.h
}
