//! Loading a vault picture for drawing (DEC-0102): the header is checked, the picture is decoded scaled to
//! the size rule, uploaded, and kept in the least recently used cache. A picture that cannot be shown is
//! cached as a miss, so a broken file is not read again on every frame.

use std::path::Path;

use eframe::egui::{self, Id, TextureHandle, TextureOptions};
use image::{ImageReader, imageops::FilterType};

use crate::picture_budget::{fit_size, refused, texture_bytes};
use crate::picture_cache::{self, PictureCache};

/// The pictures of one context: each address and the texture loaded for it, `None` for a miss.
pub type Pictures = PictureCache<Option<TextureHandle>>;

/// The id under which the cache is kept in the context memory.
fn cache_key() -> Id {
    Id::NULL.with("studyfrog-picture-cache")
}

/// Open the picture at `file` as an image reader, with its format guessed from the content.
fn reader(file: &Path) -> Option<ImageReader<std::io::BufReader<std::fs::File>>> {
    ImageReader::open(file).ok()?.with_guessed_format().ok()
}

/// Decode the picture at `file` scaled to the size rule. `None` when it cannot be read, is not a picture,
/// or its header declares more pixels than the budget allows; a refused picture is never decoded.
fn decode(file: &Path) -> Option<egui::ColorImage> {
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
    Some(egui::ColorImage::from_rgba_unmultiplied(
        [w as usize, h as usize],
        rgba.as_raw(),
    ))
}

/// The texture of the picture at `file`, drawn under `uri`: from the cache when it is held, otherwise
/// decoded and uploaded. The decoded copy is moved into the upload and dropped there, so only the GPU
/// texture stays. `None` when the picture cannot be shown.
pub fn load(ctx: &egui::Context, uri: &str, file: &Path) -> Option<TextureHandle> {
    let held = ctx.data_mut(|d| {
        picture_cache::lookup(d.get_temp_mut_or_default::<Pictures>(cache_key()), uri)
    });
    if let Some(texture) = held {
        return texture;
    }
    let texture = decode(file).map(|image| ctx.load_texture(uri, image, TextureOptions::default()));
    let bytes = texture.as_ref().map_or(0, |t| {
        let [w, h] = t.size();
        texture_bytes(w, h)
    });
    // Dropped outside the lock: a texture handle frees itself through the context.
    let dropped = ctx.data_mut(|d| {
        picture_cache::insert(
            d.get_temp_mut_or_default::<Pictures>(cache_key()),
            uri,
            texture.clone(),
            bytes,
        )
    });
    drop(dropped);
    texture
}
