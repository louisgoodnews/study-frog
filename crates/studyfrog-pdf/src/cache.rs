//! In-memory and disk LRU caching for rasterized PDF excerpts.

use std::collections::VecDeque;

use crate::error::PdfError;
use crate::render::{Pixels, pixels_to_png};

pub use crate::cache_key::{crop_cache_filename, make_crop_cache_key};
pub use crate::cache_raster::{cache_get_or_rasterize, rasterize_crop};

/// A normalized lookup key identifying a rasterized crop excerpt.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CropCacheKey {
    /// Source document path or URI.
    pub path: String,
    /// 1-based page number.
    pub page: u32,
    /// X coordinate on the page (in points, rounded).
    pub x: u32,
    /// Y coordinate on the page (in points, rounded).
    pub y: u32,
    /// Width of the crop (in points, rounded).
    pub w: u32,
    /// Height of the crop (in points, rounded).
    pub h: u32,
    /// Scale factor multiplied by 1000 and rounded for deterministic comparison.
    pub scale_milli: u32,
}

/// A rasterized crop image buffer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RasterCrop {
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
    /// RGBA byte buffer (4 bytes per pixel).
    pub rgba: Vec<u8>,
}

/// Bounded LRU cache of rasterized PDF crops.
///
/// Front of `entries` is the most recently used (MRU) item; back is least recently used (LRU).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CropLruCache {
    /// Maximum number of entries retained.
    pub capacity: usize,
    /// Ordered entries (MRU at front, LRU at back).
    pub entries: VecDeque<(CropCacheKey, RasterCrop)>,
}

/// Creates a new `CropLruCache` with the given capacity.
pub fn new_crop_cache(capacity: usize) -> CropLruCache {
    CropLruCache {
        capacity,
        entries: VecDeque::with_capacity(capacity),
    }
}

/// Retrieves a reference to a cached raster crop, promoting it to the front of the LRU queue.
pub fn cache_get<'a>(cache: &'a mut CropLruCache, key: &CropCacheKey) -> Option<&'a RasterCrop> {
    let pos = cache.entries.iter().position(|(k, _)| k == key)?;
    if pos != 0
        && let Some(entry) = cache.entries.remove(pos)
    {
        cache.entries.push_front(entry);
    }
    cache.entries.front().map(|(_, v)| v)
}

/// Inserts or updates an entry in the LRU cache, evicting the oldest if capacity is exceeded.
pub fn cache_put(cache: &mut CropLruCache, key: CropCacheKey, value: RasterCrop) {
    if let Some(pos) = cache.entries.iter().position(|(k, _)| k == &key) {
        cache.entries.remove(pos);
    }
    if cache.capacity == 0 {
        return;
    }
    while cache.entries.len() >= cache.capacity {
        cache.entries.pop_back();
    }
    cache.entries.push_front((key, value));
}

/// Returns the number of cached entries.
pub fn cache_len(cache: &CropLruCache) -> usize {
    cache.entries.len()
}

/// Clears all entries from the cache.
pub fn cache_clear(cache: &mut CropLruCache) {
    cache.entries.clear();
}

/// Converts render `Pixels` into a `RasterCrop`.
pub fn raster_crop_from_pixels(pixels: Pixels) -> RasterCrop {
    RasterCrop {
        width: pixels.width,
        height: pixels.height,
        rgba: pixels.rgba,
    }
}

/// Converts a `RasterCrop` into render `Pixels`.
pub fn raster_crop_to_pixels(crop: &RasterCrop) -> Pixels {
    Pixels {
        width: crop.width,
        height: crop.height,
        rgba: crop.rgba.clone(),
    }
}

/// Encodes a `RasterCrop` into PNG image bytes for disk persistence.
pub fn raster_crop_to_png(crop: &RasterCrop) -> Result<Vec<u8>, PdfError> {
    pixels_to_png(&raster_crop_to_pixels(crop))
}

/// Decodes PNG image bytes from disk into a `RasterCrop`.
pub fn raster_crop_from_png(png_bytes: &[u8]) -> Result<RasterCrop, PdfError> {
    let img = image::load_from_memory(png_bytes)
        .map_err(|e| PdfError::Invalid(e.to_string()))?
        .to_rgba8();
    Ok(RasterCrop {
        width: img.width(),
        height: img.height(),
        rgba: img.into_raw(),
    })
}
