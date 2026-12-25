//! Reading and writing picture bytes: the format from the file extension, the size check from the header,
//! and the encoding back in the same format. Pure.

use std::io::Cursor;

use image::{DynamicImage, ImageFormat, ImageReader};

use super::MAX_PIXELS;
use crate::session::ServiceError;

/// The picture format of a file extension; an error for a type that cannot be edited.
pub fn format_of(ext: &str) -> Result<ImageFormat, ServiceError> {
    ImageFormat::from_extension(ext)
        .filter(|f| matches!(f, ImageFormat::Png | ImageFormat::Jpeg | ImageFormat::Gif))
        .ok_or_else(|| {
            ServiceError::Invalid("only png, jpg and gif pictures can be edited".to_owned())
        })
}

/// Refuses a picture whose header declares more than `MAX_PIXELS` pixels, before any pixel is decoded.
pub fn check_size(bytes: &[u8], format: ImageFormat) -> Result<(), ServiceError> {
    let (w, h) = ImageReader::with_format(Cursor::new(bytes), format)
        .into_dimensions()
        .map_err(|_| ServiceError::Invalid("the picture could not be read".to_owned()))?;
    if u64::from(w) * u64::from(h) > MAX_PIXELS {
        return Err(ServiceError::Invalid(
            "that picture is too large to edit".to_owned(),
        ));
    }
    Ok(())
}

/// Decodes the picture bytes of `format`.
pub fn decode(bytes: &[u8], format: ImageFormat) -> Result<DynamicImage, ServiceError> {
    image::load_from_memory_with_format(bytes, format)
        .map_err(|_| ServiceError::Invalid("the picture could not be read".to_owned()))
}

/// Encodes the picture in `format`. JPEG has no alpha channel, so it is flattened to RGB first.
pub fn encode(image: &DynamicImage, format: ImageFormat) -> Result<Vec<u8>, ServiceError> {
    let mut out = Cursor::new(Vec::new());
    let written = if format == ImageFormat::Jpeg {
        DynamicImage::ImageRgb8(image.to_rgb8()).write_to(&mut out, format)
    } else {
        image.write_to(&mut out, format)
    };
    written
        .map_err(|e| ServiceError::Io(format!("the edited picture could not be encoded: {e}")))?;
    Ok(out.into_inner())
}

/// Encodes the picture in `format`, using `jpeg_quality` (1..=100) when `format` is JPEG.
pub fn encode_with_jpeg_quality(
    image: &DynamicImage,
    format: ImageFormat,
    jpeg_quality: u8,
) -> Result<Vec<u8>, ServiceError> {
    if format != ImageFormat::Jpeg {
        return encode(image, format);
    }
    let mut out = Cursor::new(Vec::new());
    let rgb = image.to_rgb8();
    let encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, jpeg_quality);
    rgb.write_with_encoder(encoder)
        .map_err(|e| ServiceError::Io(format!("the edited picture could not be encoded: {e}")))?;
    Ok(out.into_inner())
}
