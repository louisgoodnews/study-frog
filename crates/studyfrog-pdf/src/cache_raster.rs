//! Rasterizing a crop on a cache miss, and the cached lookup that wraps it.

use crate::PdfBytes;
use crate::cache::{CropLruCache, RasterCrop, cache_get, cache_put, raster_crop_from_pixels};
use crate::cache_key::make_crop_cache_key;
use crate::crop::PdfCropAnchor;
use crate::error::PdfError;
use crate::render::{PageRect, pdf_render_region};

/// Rasterizes a rectangular excerpt from PDF bytes according to the given `PdfCropAnchor`.
pub fn rasterize_crop(
    bytes: &PdfBytes,
    anchor: &PdfCropAnchor,
    scale: f32,
) -> Result<RasterCrop, PdfError> {
    if anchor.page == 0 {
        return Err(PdfError::NoSuchPage(0));
    }
    let rect = PageRect {
        x: anchor.x,
        y: anchor.y,
        width: anchor.w,
        height: anchor.h,
    };
    let pixels = pdf_render_region(bytes, (anchor.page - 1) as usize, rect, scale)?;
    Ok(raster_crop_from_pixels(pixels))
}

/// Retrieves a cached crop or rasterizes it on miss, updating the LRU cache.
pub fn cache_get_or_rasterize(
    cache: &mut CropLruCache,
    bytes: &PdfBytes,
    anchor: &PdfCropAnchor,
    scale: f32,
) -> Result<RasterCrop, PdfError> {
    let key = make_crop_cache_key(anchor, scale);
    if let Some(hit) = cache_get(cache, &key) {
        return Ok(hit.clone());
    }
    let raster = rasterize_crop(bytes, anchor, scale)?;
    cache_put(cache, key, raster.clone());
    Ok(raster)
}
