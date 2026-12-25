#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Cropping, turning, and resizing pictures: the pure edit and the vault copy keeping the original.

use std::fs;
use std::io::Cursor;

use image::{DynamicImage, ImageFormat, RgbaImage};
use studyfrog_service::image_edit::{CropBox, EditOp, MAX_PIXELS, Resample, Turn, apply};
use studyfrog_service::image_edit_vault::{annotate_picture, edit_picture};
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

/// Shorthand `CropBox` constructor.
fn crop(x: u32, y: u32, w: u32, h: u32) -> EditOp {
    EditOp::Crop(CropBox { x, y, w, h })
}

/// Shorthand `Resize` constructor.
fn resize(width: u32, height: u32, keep_aspect: bool, filter: Resample) -> EditOp {
    EditOp::Resize {
        width,
        height,
        keep_aspect,
        filter,
    }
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
    let cut = image::load_from_memory(&apply(&src, "png", crop(1, 1, 2, 2)).unwrap()).unwrap();
    assert_eq!((cut.width(), cut.height()), (2, 2));
    assert_eq!(cut.to_rgba8().get_pixel(0, 0).0, [1, 1, 0, 255]);
    assert!(apply(&src, "png", crop(3, 0, 2, 1)).is_err());
    assert!(apply(&src, "png", crop(0, 0, 0, 1)).is_err());
    assert!(apply(&src, "png", crop(u32::MAX, 0, 2, 1)).is_err());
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
    assert!(
        edit_picture(
            &session,
            "assets/..\\secret.png",
            EditOp::Rotate(Turn::Left)
        )
        .is_err()
    );
    assert!(edit_picture(&session, "assets/C:secret.png", EditOp::Rotate(Turn::Left)).is_err());

    let re_edited = edit_picture(&session, &edited, EditOp::Rotate(Turn::Half)).unwrap();
    assert!(re_edited.starts_with("assets/map-edited-") && !re_edited.contains("-edited-edited-"));
    let marked = annotate_picture(&session, &re_edited, &[]).unwrap();
    let edited_marked = edit_picture(&session, &marked, EditOp::Rotate(Turn::Left)).unwrap();
    assert!(edited_marked.starts_with("assets/map-edited-") && !edited_marked.contains("-marked-"));
    let _ = fs::remove_dir_all(&base);
}

#[test]
fn resize_scales_exact_or_keeps_aspect_and_rejects_invalid_sizes() {
    let exact = apply(&png(8, 4), "png", resize(4, 6, false, Resample::Lanczos3)).unwrap();
    assert_eq!(size(&exact), (4, 6));

    let fitted = apply(&png(8, 4), "png", resize(4, 4, true, Resample::Nearest)).unwrap();
    assert_eq!(size(&fitted), (4, 2));

    let thin = apply(&png(100, 1), "png", resize(10, 10, true, Resample::Nearest)).unwrap();
    assert_eq!(size(&thin), (10, 1));

    for (w, h) in [(0, 4), (4, 0), (5000, 5000)] {
        assert!(u64::from(w) * u64::from(h) == 0 || u64::from(w) * u64::from(h) > MAX_PIXELS);
        assert!(apply(&png(4, 4), "png", resize(w, h, false, Resample::Lanczos3)).is_err());
    }
}
