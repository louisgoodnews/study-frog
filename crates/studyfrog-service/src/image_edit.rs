//! Editing picture bytes: crop, turn, resize, or burn in annotations, written back in the same format.
//! Pure: no vault and no display, so it is unit-testable. The vault side is in `image_edit_vault`.

mod codec;
mod geometry;

use crate::image_marks::{Mark, render_marks};
use crate::session::ServiceError;

/// Largest picture, in pixels, that an edit decodes. The header is checked before any pixel is decoded.
pub const MAX_PIXELS: u64 = 24_000_000;
/// Explicit JPEG quality used when encoding annotated pictures.
const ANNOTATED_JPEG_QUALITY: u8 = 92;

/// A turn of the picture: a quarter turn clockwise or counter-clockwise, or a half turn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Turn {
    /// A quarter turn clockwise.
    Right,
    /// A quarter turn counter-clockwise.
    Left,
    /// A half turn.
    Half,
}

/// Resampling filter used when resizing a picture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Resample {
    /// High-quality Lanczos3 filter for downscaling or smooth upscaling.
    Lanczos3,
    /// Nearest-neighbor filter preserving sharp pixel edges.
    Nearest,
}

/// A rectangle of the source picture in pixels: the top-left corner and the size.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CropBox {
    /// Left edge, in pixels.
    pub x: u32,
    /// Top edge, in pixels.
    pub y: u32,
    /// Width, in pixels; must be above zero.
    pub w: u32,
    /// Height, in pixels; must be above zero.
    pub h: u32,
}

/// One edit of a picture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditOp {
    /// Keep only the given rectangle.
    Crop(CropBox),
    /// Turn the picture.
    Rotate(Turn),
    /// Resize the picture to `(width, height)`, optionally preserving aspect ratio.
    Resize {
        /// Target width in pixels; must be above zero.
        width: u32,
        /// Target height in pixels; must be above zero.
        height: u32,
        /// Whether to fit within `(width, height)` while preserving source aspect ratio.
        keep_aspect: bool,
        /// Resampling filter to apply.
        filter: Resample,
    },
}

/// Applies `op` to the picture `bytes` of file extension `ext` (png, jpg, jpeg or gif) and returns the
/// edited picture in the same format.
pub fn apply(bytes: &[u8], ext: &str, op: EditOp) -> Result<Vec<u8>, ServiceError> {
    let format = codec::format_of(ext)?;
    codec::check_size(bytes, format)?;
    let image = codec::decode(bytes, format)?;
    let edited = match op {
        EditOp::Crop(rect) => geometry::crop(image, rect)?,
        EditOp::Rotate(turn) => geometry::rotate(image, turn),
        EditOp::Resize {
            width,
            height,
            keep_aspect,
            filter,
        } => geometry::resize(image, width, height, keep_aspect, filter)?,
    };
    codec::encode(&edited, format)
}

/// Burns `marks` into the picture `bytes` of file extension `ext` (png, jpg, jpeg or gif) and returns
/// the annotated picture in the same format (JPEG quality 92).
pub fn apply_marks(bytes: &[u8], ext: &str, marks: &[Mark]) -> Result<Vec<u8>, ServiceError> {
    let format = codec::format_of(ext)?;
    codec::check_size(bytes, format)?;
    let image = codec::decode(bytes, format)?;
    let marked = render_marks(image, marks)?;
    codec::encode_with_jpeg_quality(&marked, format, ANNOTATED_JPEG_QUALITY)
}
