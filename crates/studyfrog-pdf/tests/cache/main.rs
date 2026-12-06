#![allow(clippy::unwrap_used, clippy::expect_used)]
//! Tests for PDF excerpt rasterization and LRU caching.

#[path = "../common/mod.rs"]
mod common;
mod keys;
mod lru;
mod raster;

use studyfrog_pdf::cache::{CropCacheKey, RasterCrop};

fn sample_key(id: u32) -> CropCacheKey {
    CropCacheKey {
        path: format!("doc{id}.pdf"),
        page: id,
        x: 10 * id,
        y: 20 * id,
        w: 100,
        h: 50,
        scale_milli: 1000,
    }
}

fn sample_crop(val: u8, w: u32, h: u32) -> RasterCrop {
    RasterCrop {
        width: w,
        height: h,
        rgba: vec![val; (w * h * 4) as usize],
    }
}
