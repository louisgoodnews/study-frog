//! The pixel operations of an edit: cropping to a rectangle and turning by quarter or half turns. Pure.

use image::DynamicImage;

use super::{CropBox, Turn};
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
