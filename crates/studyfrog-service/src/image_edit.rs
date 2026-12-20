//! Editing picture bytes: crop to a rectangle, or turn by a quarter or half turn, written back in the same
//! format. Pure: no vault and no display, so it is unit-testable. The vault side is in `image_edit_vault`.

mod codec;
mod geometry;

use crate::session::ServiceError;

/// Largest picture, in pixels, that an edit decodes. The header is checked before any pixel is decoded.
pub const MAX_PIXELS: u64 = 24_000_000;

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
    };
    codec::encode(&edited, format)
}
