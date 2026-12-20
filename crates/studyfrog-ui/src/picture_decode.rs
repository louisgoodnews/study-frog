//! Decoding a vault picture for the picture worker (DEC-0102): the header is checked, the picture is decoded
//! scaled to the size rule, and its pixels are returned for upload. Runs off the UI thread.

use std::fs::File;
use std::io::BufReader;
use std::path::Path;

use eframe::egui::ColorImage;
use image::{ImageReader, imageops::FilterType};

use crate::picture_budget::{fit_size, refused};

/// Open the picture at `file` as an image reader, with its format guessed from the content.
fn reader(file: &Path) -> Option<ImageReader<BufReader<File>>> {
    ImageReader::open(file).ok()?.with_guessed_format().ok()
}

/// Decode the picture at `file` scaled to the size rule. `None` when it cannot be read, is not a picture,
/// or its header declares more pixels than the budget allows; a refused picture is never decoded.
pub fn decode(file: &Path) -> Option<ColorImage> {
    let (width, height) = reader(file)?.into_dimensions().ok()?;
    if refused(width, height) {
        return None;
    }
    let picture = reader(file)?.decode().ok()?;
    let (w, h) = fit_size(picture.width(), picture.height());
    let rgba = if (w, h) == (picture.width(), picture.height()) {
        picture.to_rgba8()
    } else {
        picture.resize_exact(w, h, FilterType::Triangle).to_rgba8()
    };
    Some(ColorImage::from_rgba_unmultiplied(
        [w as usize, h as usize],
        rgba.as_raw(),
    ))
}
