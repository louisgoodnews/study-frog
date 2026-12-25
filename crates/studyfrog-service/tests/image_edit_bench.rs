#![allow(clippy::unwrap_used, clippy::expect_used)] // benchmark test may unwrap
//! Wall-clock benchmark for EPIC-094 slice 6: rotate, crop, resize, and annotate on 1600x1200,
//! 6000x4000, and 24 Mpx PNG & JPEG fixtures. Run with:
//! `cargo test --release -p studyfrog-service --test image_edit_bench -- --ignored --nocapture`

use std::io::Cursor;
use std::time::Instant;

use image::{DynamicImage, ImageFormat, Rgba, RgbaImage};
use studyfrog_service::image_edit::{CropBox, EditOp, Resample, Turn, apply, apply_marks};
use studyfrog_service::image_marks::{Mark, Point};

/// Builds deterministic RGB/RGBA picture bytes of `(w, h)` encoded as `format`.
fn fixture(w: u32, h: u32, format: ImageFormat) -> Vec<u8> {
    let img = RgbaImage::from_fn(w, h, |x, y| {
        Rgba([(x % 251) as u8, (y % 251) as u8, ((x + y) % 251) as u8, 255])
    });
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

/// Measures a single operation in milliseconds.
fn timed<F: FnOnce() -> Vec<u8>>(f: F) -> (f64, usize) {
    let start = Instant::now();
    let out = f();
    (start.elapsed().as_secs_f64() * 1000.0, out.len())
}

#[test]
#[ignore]
fn measure_image_edit_and_annotate_wall_clock() {
    let marks = vec![
        Mark::Box {
            from: Point { x: 0.1, y: 0.1 },
            to: Point { x: 0.8, y: 0.8 },
        },
        Mark::Arrow {
            from: Point { x: 0.15, y: 0.85 },
            to: Point { x: 0.55, y: 0.45 },
        },
        Mark::Text {
            at: Point { x: 0.2, y: 0.2 },
            text: "StudyFrog Benchmark 0123".to_owned(),
        },
    ];
    let cases = [
        ("1600x1200", 1600_u32, 1200_u32),
        ("4898x4898_24Mpx", 4898, 4898),
        ("6000x4000_24Mpx", 6000, 4000),
    ];
    for (label, w, h) in cases {
        for (ext, fmt) in [("png", ImageFormat::Png), ("jpg", ImageFormat::Jpeg)] {
            let bytes = fixture(w, h, fmt);
            let (rot_ms, _) = timed(|| apply(&bytes, ext, EditOp::Rotate(Turn::Right)).unwrap());
            let (crop_ms, _) = timed(|| {
                apply(
                    &bytes,
                    ext,
                    EditOp::Crop(CropBox {
                        x: w / 4,
                        y: h / 4,
                        w: w / 2,
                        h: h / 2,
                    }),
                )
                .unwrap()
            });
            let (res_ms, _) = timed(|| {
                apply(
                    &bytes,
                    ext,
                    EditOp::Resize {
                        width: w / 2,
                        height: h / 2,
                        keep_aspect: true,
                        filter: Resample::Lanczos3,
                    },
                )
                .unwrap()
            });
            let (mark_ms, out_len) = timed(|| apply_marks(&bytes, ext, &marks).unwrap());
            println!(
                "{label} ({ext}, in={} KB, out={} KB): rotate={rot_ms:.1} ms, crop={crop_ms:.1} ms, resize={res_ms:.1} ms, annotate={mark_ms:.1} ms",
                bytes.len() / 1024,
                out_len / 1024
            );
        }
    }
}
