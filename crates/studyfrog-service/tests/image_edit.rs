#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Cropping and turning pictures: the pure edit, and the vault copy that keeps the original.

use std::fs;
use std::io::Cursor;

use image::{DynamicImage, ImageFormat, RgbaImage};
use studyfrog_service::image_edit::{CropBox, EditOp, Turn, apply};
use studyfrog_service::image_edit_vault::edit_picture;
use studyfrog_service::images::add_image;
use studyfrog_service::session::open_vault;

/// A PNG of `w` by `h` pixels, encoded in memory.
fn png(w: u32, h: u32) -> Vec<u8> {
    let img = RgbaImage::from_fn(w, h, |x, y| image::Rgba([x as u8, y as u8, 0, 255]));
    let mut out = Cursor::new(Vec::new());
    DynamicImage::ImageRgba8(img)
        .write_to(&mut out, ImageFormat::Png)
        .unwrap();
    out.into_inner()
}

/// The size of the picture in `bytes`.
fn size(bytes: &[u8]) -> (u32, u32) {
    let img = image::load_from_memory(bytes).unwrap();
    (img.width(), img.height())
}

#[test]
fn rotation_swaps_the_sides_and_keeps_the_format() {
    let src = png(4, 2);
    let right = apply(&src, "png", EditOp::Rotate(Turn::Right)).unwrap();
    assert_eq!(size(&right), (2, 4));
    assert_eq!(image::guess_format(&right).unwrap(), ImageFormat::Png);
    let left = apply(&src, "PNG", EditOp::Rotate(Turn::Left)).unwrap();
    assert_eq!(size(&left), (2, 4));
    let half = apply(&src, "png", EditOp::Rotate(Turn::Half)).unwrap();
    assert_eq!(size(&half), (4, 2));
}

#[test]
fn crop_keeps_the_rectangle_and_refuses_bad_ones() {
    let src = png(4, 3);
    let rect = CropBox {
        x: 1,
        y: 1,
        w: 2,
        h: 2,
    };
    let cut = image::load_from_memory(&apply(&src, "png", EditOp::Crop(rect)).unwrap()).unwrap();
    assert_eq!((cut.width(), cut.height()), (2, 2));
    assert_eq!(cut.to_rgba8().get_pixel(0, 0).0, [1, 1, 0, 255]);

    let past_edge = CropBox {
        x: 3,
        y: 0,
        w: 2,
        h: 1,
    };
    assert!(apply(&src, "png", EditOp::Crop(past_edge)).is_err());
    let empty = CropBox {
        x: 0,
        y: 0,
        w: 0,
        h: 1,
    };
    assert!(apply(&src, "png", EditOp::Crop(empty)).is_err());
    let wrapping = CropBox {
        x: u32::MAX,
        y: 0,
        w: 2,
        h: 1,
    };
    assert!(apply(&src, "png", EditOp::Crop(wrapping)).is_err());
}

#[test]
fn other_types_and_broken_bytes_are_refused() {
    assert!(apply(&png(2, 2), "bmp", EditOp::Rotate(Turn::Right)).is_err());
    assert!(apply(b"not a picture", "png", EditOp::Rotate(Turn::Right)).is_err());
}

#[test]
fn an_edit_is_saved_as_a_new_file_and_the_original_stays() {
    let base = std::env::temp_dir().join(format!("studyfrog-edit-{}", std::process::id()));
    let (vault, outside) = (base.join("vault"), base.join("outside"));
    fs::create_dir_all(&vault).unwrap();
    fs::create_dir_all(&outside).unwrap();
    let (session, _) = open_vault(vault.to_str().unwrap()).unwrap();
    let source = outside.join("map.png");
    fs::write(&source, png(4, 2)).unwrap();
    let original = add_image(&session, &source).unwrap();

    let edited = edit_picture(&session, &original, EditOp::Rotate(Turn::Right)).unwrap();
    assert_ne!(edited, original);
    assert!(
        edited.starts_with("assets/map-edited-") && edited.ends_with(".png"),
        "{edited}"
    );
    assert_eq!(size(&fs::read(vault.join(&edited)).unwrap()), (2, 4));
    assert_eq!(fs::read(vault.join(&original)).unwrap(), png(4, 2));

    assert!(edit_picture(&session, "notes/map.png", EditOp::Rotate(Turn::Left)).is_err());
    assert!(edit_picture(&session, "assets/../secret.png", EditOp::Rotate(Turn::Left)).is_err());
    let _ = fs::remove_dir_all(&base);
}
