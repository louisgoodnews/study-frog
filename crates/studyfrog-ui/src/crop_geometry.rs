//! The drag geometry of a crop (EPIC-094 slice 2): where a drag over the shown picture lands in picture
//! pixels, clamped to the picture and at least the minimum size, and back again for drawing. Pure: no
//! display, so it is tested directly (`crop_geometry/tests.rs`).

use eframe::egui::{Pos2, Rect, pos2, vec2};
use studyfrog_service::image_edit::CropBox;

#[cfg(test)]
mod tests;

/// The smallest side, in picture pixels, a crop may have. A picture smaller than this on a side may be
/// cropped to its full size on that side.
pub const MIN_SIDE_PX: u32 = 8;

/// Step size in picture pixels for keyboard arrow nudges and resizes.
pub const NUDGE_STEP_PX: i32 = 8;

/// A crop being made on a picture: its vault path and the rectangle the last drag gave. `rect` is `None`
/// until a drag gives one large enough.
#[derive(Debug, Clone, PartialEq)]
pub struct CropEdit {
    /// Vault-relative path of the picture.
    pub path: String,
    /// The rectangle, in picture pixels, that the last drag gave.
    pub rect: Option<CropBox>,
}

/// The picture point under the screen point `p`, in picture pixels, clamped to the picture. `None` when the
/// shown picture has no area.
pub fn to_pixels(p: Pos2, shown: Rect, pixels: [u32; 2]) -> Option<Pos2> {
    if shown.width() <= 0.0 || shown.height() <= 0.0 {
        return None;
    }
    // Multiplying before dividing keeps exact pixel edges exact, so `ceil` does not add one pixel.
    let x = ((p.x - shown.min.x) * pixels[0] as f32 / shown.width()).clamp(0.0, pixels[0] as f32);
    let y = ((p.y - shown.min.y) * pixels[1] as f32 / shown.height()).clamp(0.0, pixels[1] as f32);
    Some(pos2(x, y))
}

/// The crop a drag from `start` to `end` makes on the shown picture: the two corners, clamped to the
/// picture and rounded outward to whole pixels. `None` when a side is below the minimum.
pub fn drag_box(start: Pos2, end: Pos2, shown: Rect, pixels: [u32; 2]) -> Option<CropBox> {
    let a = to_pixels(start, shown, pixels)?;
    let b = to_pixels(end, shown, pixels)?;
    let x0 = a.x.min(b.x).floor() as u32;
    let y0 = a.y.min(b.y).floor() as u32;
    let x1 = (a.x.max(b.x).ceil() as u32).min(pixels[0]);
    let y1 = (a.y.max(b.y).ceil() as u32).min(pixels[1]);
    let w = x1.saturating_sub(x0);
    let h = y1.saturating_sub(y0);
    let min_w = MIN_SIDE_PX.min(pixels[0]).max(1);
    let min_h = MIN_SIDE_PX.min(pixels[1]).max(1);
    (w >= min_w && h >= min_h).then_some(CropBox { x: x0, y: y0, w, h })
}

/// The screen rectangle of `rect` on the shown picture: the inverse of `drag_box` up to rounding. `None`
/// when the picture has no pixels.
pub fn box_to_screen(rect: CropBox, shown: Rect, pixels: [u32; 2]) -> Option<Rect> {
    if pixels[0] == 0 || pixels[1] == 0 {
        return None;
    }
    let sx = shown.width() / pixels[0] as f32;
    let sy = shown.height() / pixels[1] as f32;
    let min = shown.min + vec2(rect.x as f32 * sx, rect.y as f32 * sy);
    Some(Rect::from_min_size(
        min,
        vec2(rect.w as f32 * sx, rect.h as f32 * sy),
    ))
}

/// Centered 50% crop box used when keyboard nudging begins without an existing rectangle.
pub fn default_box(pixels: [u32; 2]) -> Option<CropBox> {
    if pixels[0] == 0 || pixels[1] == 0 {
        return None;
    }
    let min_w = MIN_SIDE_PX.min(pixels[0]).max(1);
    let min_h = MIN_SIDE_PX.min(pixels[1]).max(1);
    let w = (pixels[0] / 2).max(min_w).min(pixels[0]);
    let h = (pixels[1] / 2).max(min_h).min(pixels[1]);
    Some(CropBox {
        x: (pixels[0] - w) / 2,
        y: (pixels[1] - h) / 2,
        w,
        h,
    })
}

/// Moves `rect` by `(dx, dy)` pixels while keeping it inside `pixels`.
pub fn nudge_box(rect: CropBox, dx: i32, dy: i32, pixels: [u32; 2]) -> CropBox {
    let max_x = pixels[0].saturating_sub(rect.w) as i64;
    let max_y = pixels[1].saturating_sub(rect.h) as i64;
    let x = (i64::from(rect.x) + i64::from(dx)).clamp(0, max_x) as u32;
    let y = (i64::from(rect.y) + i64::from(dy)).clamp(0, max_y) as u32;
    CropBox { x, y, ..rect }
}

/// Resizes the right/bottom edges of `rect` by `(dw, dh)` pixels while respecting minimum and picture bounds.
pub fn resize_box(rect: CropBox, dw: i32, dh: i32, pixels: [u32; 2]) -> CropBox {
    let min_w = MIN_SIDE_PX.min(pixels[0]).max(1) as i64;
    let min_h = MIN_SIDE_PX.min(pixels[1]).max(1) as i64;
    let max_w = pixels[0].saturating_sub(rect.x) as i64;
    let max_h = pixels[1].saturating_sub(rect.y) as i64;
    let w = (i64::from(rect.w) + i64::from(dw)).clamp(min_w, max_w.max(min_w)) as u32;
    let h = (i64::from(rect.h) + i64::from(dh)).clamp(min_h, max_h.max(min_h)) as u32;
    CropBox { w, h, ..rect }
}
