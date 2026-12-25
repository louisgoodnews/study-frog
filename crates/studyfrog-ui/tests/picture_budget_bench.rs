#![allow(clippy::unwrap_used, clippy::expect_used)]
//! EPIC-093 Criterion 4: inline picture decode-to-fit, 24 Mpx header refusal, 32 MiB card cap,
//! 64 MiB LRU cache cap, and reference-machine first-frame upload + memory delta benchmark.

mod common;

use std::time::Instant;

use common::views::{harness, open_model};
use eframe::egui::TextureOptions;
use image::codecs::png::{CompressionType, FilterType, PngEncoder};
use image::{ColorType, ImageEncoder, Rgba, RgbaImage};
use studyfrog_ui::picture_budget::{
    CACHE_BUDGET_BYTES, CARD_BUDGET_BYTES, fit_size, refused, texture_bytes,
};
use studyfrog_ui::picture_cache::{PictureCache, insert, lookup};
use studyfrog_ui::picture_card::{CardPictures, admit_in};
use studyfrog_ui::picture_decode::decode;

#[global_allocator]
static ALLOC: dhat::Alloc = dhat::Alloc;

fn png_header_only(w: u32, h: u32) -> Vec<u8> {
    let mut buf = vec![137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13];
    buf.extend_from_slice(b"IHDR");
    buf.extend_from_slice(&w.to_be_bytes());
    buf.extend_from_slice(&h.to_be_bytes());
    buf.extend_from_slice(&[8, 6, 0, 0, 0, 0, 0, 0, 0]);
    buf
}

fn write_png(path: &std::path::Path, w: u32, h: u32) {
    let img = RgbaImage::from_pixel(w, h, Rgba([20, 120, 220, 255]));
    let mut bytes = Vec::new();
    PngEncoder::new_with_quality(&mut bytes, CompressionType::Fast, FilterType::NoFilter)
        .write_image(img.as_raw(), w, h, ColorType::Rgba8.into())
        .unwrap();
    std::fs::write(path, bytes).unwrap();
}

#[test]
fn header_over_24_mpx_is_refused_without_decoding() {
    assert!(refused(6001, 4001));
    assert!(!refused(6000, 4000));
    let dir = common::temp_dir("refuse-24mpx");
    let file = dir.path.join("huge.png");
    std::fs::write(&file, png_header_only(5000, 5000)).unwrap();
    assert!(decode(&file).is_none());
}

#[test]
fn six_thousand_by_four_thousand_scales_to_1600x1066_within_budget() {
    let (w, h) = fit_size(6000, 4000);
    assert_eq!((w, h), (1600, 1066));
    assert!(texture_bytes(w as usize, h as usize) <= 9_800_000);
    let dir = common::temp_dir("decode-6k");
    let file = dir.path.join("big.png");
    write_png(&file, 6000, 4000);
    let decoded = decode(&file).unwrap();
    assert_eq!(decoded.size, [1600, 1066]);
}

#[test]
fn card_budget_caps_four_10_mib_pictures_at_32_mib() {
    let mut card = CardPictures::default();
    let ten_mib = 10 * 1024 * 1024;
    assert_eq!(CARD_BUDGET_BYTES, 32 * 1024 * 1024);
    assert!(admit_in(&mut card, "p1", ten_mib));
    assert!(admit_in(&mut card, "p2", ten_mib));
    assert!(admit_in(&mut card, "p3", ten_mib));
    assert!(!admit_in(&mut card, "p4", ten_mib));
}

#[test]
fn cache_evicts_lru_to_stay_within_64_mib() {
    let mut cache = PictureCache::default();
    let sixteen_mib = 16 * 1024 * 1024;
    assert_eq!(CACHE_BUDGET_BYTES, 64 * 1024 * 1024);
    for i in 0..4 {
        assert!(insert(&mut cache, &format!("k{i}"), i, sixteen_mib).is_empty());
    }
    let dropped = insert(&mut cache, "k4", 4, sixteen_mib);
    assert_eq!(dropped, vec![0]);
    assert_eq!(lookup(&mut cache, "k0"), None);
    assert_eq!(lookup(&mut cache, "k4"), Some(4));
}

#[cfg(windows)]
fn working_set_bytes() -> u64 {
    let pid = std::process::id().to_string();
    let out = std::process::Command::new("powershell")
        .args([
            "-NoProfile",
            "-Command",
            &format!("(Get-Process -Id {pid}).WorkingSet64"),
        ])
        .output()
        .unwrap();
    String::from_utf8_lossy(&out.stdout)
        .trim()
        .parse()
        .unwrap_or(0)
}

#[cfg(not(windows))]
fn working_set_bytes() -> u64 {
    0
}

#[test]
#[ignore]
fn measure_picture_decode_and_first_frame_upload_on_reference_machine() {
    let _profiler = dhat::Profiler::builder().testing().build();
    let dir = common::temp_dir("picture-budget-bench");
    let p_1600 = dir.path.join("p1600.png");
    let p_6000 = dir.path.join("p6000.png");
    let p_24m = dir.path.join("p24m.png");
    write_png(&p_1600, 1600, 1200);
    write_png(&p_6000, 6000, 4000);
    std::fs::write(&p_24m, png_header_only(5000, 5000)).unwrap();
    let mut h = harness(open_model());
    h.run_steps(3);
    let base_heap = dhat::HeapStats::get().curr_bytes;
    let base_ws = working_set_bytes();
    let mut kept = Vec::new();
    for (name, path) in [
        ("1600x1200", &p_1600),
        ("6000x4000", &p_6000),
        ("24Mpx+", &p_24m),
    ] {
        let t0 = Instant::now();
        let decoded = decode(path);
        let dec_ms = t0.elapsed().as_secs_f64() * 1000.0;
        let t1 = Instant::now();
        let uploaded = decoded.map(|img| h.ctx.load_texture(name, img, TextureOptions::default()));
        h.run_steps(1);
        let up_ms = t1.elapsed().as_secs_f64() * 1000.0;
        let size = uploaded.as_ref().map(|t| t.size());
        println!("{name}: decode={dec_ms:.2} ms, upload+frame={up_ms:.2} ms, tex={size:?}");
        kept.push(uploaded);
    }
    let delta_heap_mib =
        dhat::HeapStats::get().curr_bytes.saturating_sub(base_heap) as f64 / (1024.0 * 1024.0);
    let delta_ws_mib = working_set_bytes().saturating_sub(base_ws) as f64 / (1024.0 * 1024.0);
    println!("delta_heap={delta_heap_mib:.2} MiB, delta_working_set={delta_ws_mib:.2} MiB");
    drop(kept);
    assert!(delta_ws_mib <= 160.0);
}
