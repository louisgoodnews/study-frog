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
