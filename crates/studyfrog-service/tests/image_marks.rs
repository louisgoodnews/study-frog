#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Picture annotations: box, arrow, text rasterization, validation limits, and vault persistence.

use std::fs;
use std::io::Cursor;

use image::{DynamicImage, ImageFormat, Rgba, RgbaImage};
use studyfrog_service::image_edit::apply_marks;
use studyfrog_service::image_edit_vault::annotate_picture;
use studyfrog_service::image_marks::{MAX_MARKS, MAX_TEXT_LEN, Mark, Point};
use studyfrog_service::images::add_image;
use studyfrog_service::session::{ServiceError, open_vault};

/// Shorthand `Mark::Box` constructor.
fn box_m(x0: f32, y0: f32, x1: f32, y1: f32) -> Mark {
    Mark::Box {
        from: Point { x: x0, y: y0 },
        to: Point { x: x1, y: y1 },
    }
}

/// Shorthand `Mark::Arrow` constructor.
fn arrow_m(x0: f32, y0: f32, x1: f32, y1: f32) -> Mark {
    Mark::Arrow {
        from: Point { x: x0, y: y0 },
        to: Point { x: x1, y: y1 },
    }
}

/// Shorthand `Mark::Text` constructor.
fn text_m(x: f32, y: f32, text: &str) -> Mark {
    Mark::Text {
        at: Point { x, y },
        text: text.to_owned(),
    }
}

/// Encodes a solid white image of `w x h` in `format`.
fn white_img(w: u32, h: u32, format: ImageFormat) -> Vec<u8> {
    let img = RgbaImage::from_pixel(w, h, Rgba([255, 255, 255, 255]));
    let mut out = Cursor::new(Vec::new());
    match format {
        ImageFormat::Jpeg => DynamicImage::ImageRgb8(DynamicImage::ImageRgba8(img).to_rgb8())
            .write_to(&mut out, format)
            .unwrap(),
        _ => DynamicImage::ImageRgba8(img)
            .write_to(&mut out, format)
            .unwrap(),
    }
    out.into_inner()
}

/// Applies `marks` to PNG `src` and decodes the RGBA image.
fn render_png(src: &[u8], marks: &[Mark]) -> RgbaImage {
    image::load_from_memory(&apply_marks(src, "png", marks).unwrap())
        .unwrap()
        .to_rgba8()
}

#[test]
fn box_and_arrow_draw_expected_red_pixels() {
    let src = white_img(100, 100, ImageFormat::Png);
    let out = render_png(
        &src,
        &[box_m(0.1, 0.1, 0.4, 0.4), arrow_m(0.6, 0.2, 0.6, 0.8)],
    );
    assert_eq!(out.get_pixel(10, 10).0, [220, 38, 38, 255]);
    assert_eq!(out.get_pixel(25, 25).0, [255, 255, 255, 255]);
    assert_eq!(out.get_pixel(59, 50).0, [220, 38, 38, 255]);
    assert_ne!(out.get_pixel(55, 72).0, [255, 255, 255, 255]);
}

#[test]
fn text_renders_quadratic_glyphs_and_handles_empty_or_missing_glyphs() {
    let src = white_img(300, 300, ImageFormat::Png);
    let marks = [
        text_m(0.1, 0.2, "Hello O8e"),
        text_m(0.1, 0.5, ""),
        text_m(0.1, 0.7, "漢字 🎉"),
    ];
    let out = render_png(&src, &marks);
    let changed = (25..180)
        .flat_map(|x| (55..95).map(move |y| (x, y)))
        .filter(|&(x, y)| out.get_pixel(x, y).0 != [255, 255, 255, 255])
        .count();
    assert!(
        changed > 30,
        "expected rendered glyph pixels, got {changed}"
    );
    let overshot = out
        .pixels()
        .any(|p| p.0[0] < 220 || p.0[1] < 38 || p.0[2] < 38);
    assert!(!overshot, "glyph coverage should never exceed 1.0");
}

#[test]
fn validation_clamps_out_of_bounds_and_rejects_bad_inputs() {
    let src = white_img(60, 60, ImageFormat::Png);
    let out = render_png(&src, &[box_m(-0.5, -0.2, 1.5, 1.2)]);
    assert_eq!(out.get_pixel(0, 0).0, [220, 38, 38, 255]);

    for bad in [
        vec![box_m(f32::NAN, 0.5, 0.8, 0.8)],
        vec![arrow_m(0.1, f32::INFINITY, 0.8, 0.8)],
        vec![box_m(0.1, 0.1, 0.2, 0.2); MAX_MARKS + 1],
        vec![text_m(0.1, 0.1, &"a".repeat(MAX_TEXT_LEN + 1))],
    ] {
        assert!(matches!(
            apply_marks(&src, "png", &bad),
            Err(ServiceError::Invalid(_))
        ));
    }
}

#[test]
fn annotate_picture_saves_marked_copy_and_keeps_original_intact() {
    let base = std::env::temp_dir().join(format!("studyfrog-marks-{}", std::process::id()));
    let (vault, outside) = (base.join("vault"), base.join("outside"));
    fs::create_dir_all(&vault).unwrap();
    fs::create_dir_all(&outside).unwrap();
    let (session, _) = open_vault(vault.to_str().unwrap()).unwrap();

    let jpg_bytes = white_img(120, 120, ImageFormat::Jpeg);
    let source = outside.join("diagram.jpg");
    fs::write(&source, &jpg_bytes).unwrap();
    let original = add_image(&session, &source).unwrap();

    let marks = [box_m(0.1, 0.1, 0.8, 0.8)];
    let marked = annotate_picture(&session, &original, &marks).unwrap();
    assert_ne!(marked, original);
    assert!(marked.starts_with("assets/diagram-marked-") && marked.ends_with(".jpg"));
    assert_eq!(fs::read(vault.join(&original)).unwrap(), jpg_bytes);

    let re_marked = annotate_picture(&session, &marked, &marks).unwrap();
    assert!(!re_marked.contains("-marked-marked-"), "{re_marked}");

    assert!(annotate_picture(&session, "notes/diagram.jpg", &marks).is_err());
    assert!(annotate_picture(&session, "assets/../secret.jpg", &marks).is_err());
    let _ = fs::remove_dir_all(&base);
}
