//! The pixel operations of an edit: cropping, turning, and resizing. Pure.

use image::DynamicImage;
use image::imageops::FilterType;

use super::{CropBox, MAX_PIXELS, Resample, Turn};
use crate::session::ServiceError;

/// The picture cut down to `rect`; refused when the rectangle is empty or reaches past the picture.
pub fn crop(image: DynamicImage, rect: CropBox) -> Result<DynamicImage, ServiceError> {
    // Sums are widened so that a rectangle near u32::MAX cannot wrap around and appear to fit.
    let fits = rect.w > 0
        && rect.h > 0
        && u64::from(rect.x) + u64::from(rect.w) <= u64::from(image.width())
        && u64::from(rect.y) + u64::from(rect.h) <= u64::from(image.height());
    if !fits {
        return Err(ServiceError::Invalid(
            "the crop area is outside the picture".to_owned(),
        ));
    }
    Ok(image.crop_imm(rect.x, rect.y, rect.w, rect.h))
}

/// The picture turned by `turn`; width and height swap for a quarter turn.
pub fn rotate(image: DynamicImage, turn: Turn) -> DynamicImage {
    match turn {
        Turn::Right => image.rotate90(),
        Turn::Left => image.rotate270(),
        Turn::Half => image.rotate180(),
    }
}

/// Resizes `image` to `(width, height)`, preserving aspect ratio within that box when `keep_aspect` is set.
pub fn resize(
    image: DynamicImage,
    width: u32,
    height: u32,
    keep_aspect: bool,
    filter: Resample,
) -> Result<DynamicImage, ServiceError> {
    if width == 0 || height == 0 || u64::from(width) * u64::from(height) > MAX_PIXELS {
        return Err(ServiceError::Invalid(
            "the resize dimensions are invalid".to_owned(),
        ));
    }
    let (tw, th) = if keep_aspect {
        fit_aspect(image.width().max(1), image.height().max(1), width, height)
    } else {
        (width, height)
    };
    let kind = match filter {
        Resample::Lanczos3 => FilterType::Lanczos3,
        Resample::Nearest => FilterType::Nearest,
    };
    Ok(image.resize_exact(tw, th, kind))
}

/// Computes target dimensions `(w, h)` that fit `(sw, sh)` inside `(max_w, max_h)` while keeping aspect ratio,
/// clamped to at least `1x1`.
fn fit_aspect(sw: u32, sh: u32, max_w: u32, max_h: u32) -> (u32, u32) {
    let (sw, sh, mw, mh) = (
        u64::from(sw),
        u64::from(sh),
        u64::from(max_w),
        u64::from(max_h),
    );
    if sw * mh >= sh * mw {
        let h = ((sh * mw + sw / 2) / sw).clamp(1, mh) as u32;
        (max_w, h)
    } else {
        let w = ((sw * mh + sh / 2) / sh).clamp(1, mw) as u32;
        (w, max_h)
    }
}
