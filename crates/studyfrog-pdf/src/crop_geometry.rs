//! Geometry of a crop rectangle: drag clamping, validity, area and page-relative coordinates.

use crate::crop::PdfCropAnchor;

/// Computes a rectangular bounding box from drag start and current positions clamped to page bounds.
///
/// Ensures minimum/maximum ordering and returns `(x, y, width, height)`.
pub fn compute_crop_rect(
    start_pos: (f32, f32),
    current_pos: (f32, f32),
    page_bounds: (f32, f32),
) -> (f32, f32, f32, f32) {
    let bound_w = if page_bounds.0.is_finite() && page_bounds.0 > 0.0 {
        page_bounds.0
    } else {
        0.0
    };
    let bound_h = if page_bounds.1.is_finite() && page_bounds.1 > 0.0 {
        page_bounds.1
    } else {
        0.0
    };

    let sx = if start_pos.0.is_finite() {
        start_pos.0.clamp(0.0, bound_w)
    } else {
        0.0
    };
    let sy = if start_pos.1.is_finite() {
        start_pos.1.clamp(0.0, bound_h)
    } else {
        0.0
    };
    let cx = if current_pos.0.is_finite() {
        current_pos.0.clamp(0.0, bound_w)
    } else {
        0.0
    };
    let cy = if current_pos.1.is_finite() {
        current_pos.1.clamp(0.0, bound_h)
    } else {
        0.0
    };

    let x = sx.min(cx);
    let y = sy.min(cy);
    let w = sx.max(cx) - x;
    let h = sy.max(cy) - y;

    (x, y, w, h)
}

/// Checks if a bounding box has finite, non-negative coordinates and non-zero positive area.
pub fn is_valid_crop_rect(x: f32, y: f32, w: f32, h: f32) -> bool {
    x.is_finite()
        && y.is_finite()
        && w.is_finite()
        && h.is_finite()
        && x >= 0.0
        && y >= 0.0
        && w > 0.0
        && h > 0.0
}

/// Checks if a `PdfCropAnchor` points to a non-empty path, valid page (>= 1), and valid non-zero crop area.
pub fn is_valid_crop_anchor(anchor: &PdfCropAnchor) -> bool {
    !anchor.path.trim().is_empty()
        && anchor.page >= 1
        && is_valid_crop_rect(anchor.x, anchor.y, anchor.w, anchor.h)
}

/// Calculates the area of a bounding box. Returns 0.0 if any dimension is non-positive or non-finite.
pub fn crop_rect_area(w: f32, h: f32) -> f32 {
    if w.is_finite() && h.is_finite() && w > 0.0 && h > 0.0 {
        w * h
    } else {
        0.0
    }
}

/// Normalizes point-based coordinates into [0.0, 1.0] relative to `page_bounds`.
pub fn points_to_normalized(
    rect: (f32, f32, f32, f32),
    page_bounds: (f32, f32),
) -> (f32, f32, f32, f32) {
    if page_bounds.0 <= 0.0 || page_bounds.1 <= 0.0 {
        return (0.0, 0.0, 0.0, 0.0);
    }
    (
        rect.0 / page_bounds.0,
        rect.1 / page_bounds.1,
        rect.2 / page_bounds.0,
        rect.3 / page_bounds.1,
    )
}

/// Converts normalized [0.0, 1.0] coordinates into point coordinates given `page_bounds`.
pub fn normalized_to_points(
    rect: (f32, f32, f32, f32),
    page_bounds: (f32, f32),
) -> (f32, f32, f32, f32) {
    let pw = page_bounds.0.max(0.0);
    let ph = page_bounds.1.max(0.0);
    (rect.0 * pw, rect.1 * ph, rect.2 * pw, rect.3 * ph)
}
