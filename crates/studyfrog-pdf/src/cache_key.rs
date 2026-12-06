//! Keys and file names of cached crops, derived from a crop anchor and a render scale.

use crate::cache::CropCacheKey;
use crate::crop::PdfCropAnchor;

/// Constructs a `CropCacheKey` from a `PdfCropAnchor` and render scale.
pub fn make_crop_cache_key(anchor: &PdfCropAnchor, scale: f32) -> CropCacheKey {
    let x = if anchor.x.is_finite() && anchor.x > 0.0 {
        anchor.x.round() as u32
    } else {
        0
    };
    let y = if anchor.y.is_finite() && anchor.y > 0.0 {
        anchor.y.round() as u32
    } else {
        0
    };
    let w = if anchor.w.is_finite() && anchor.w > 0.0 {
        anchor.w.round() as u32
    } else {
        0
    };
    let h = if anchor.h.is_finite() && anchor.h > 0.0 {
        anchor.h.round() as u32
    } else {
        0
    };
    let scale_milli = if scale.is_finite() && scale > 0.0 {
        (scale * 1000.0).round() as u32
    } else {
        0
    };

    CropCacheKey {
        path: anchor.path.clone(),
        page: anchor.page,
        x,
        y,
        w,
        h,
        scale_milli,
    }
}

/// Generates a deterministic filesystem-safe filename for persisting a crop to disk.
pub fn crop_cache_filename(key: &CropCacheKey) -> String {
    let clean_path: String = key
        .path
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    if clean_path.is_empty() {
        format!(
            "crop_p{}_x{}_y{}_w{}_h{}_s{}.png",
            key.page, key.x, key.y, key.w, key.h, key.scale_milli
        )
    } else {
        format!(
            "{clean_path}_p{}_x{}_y{}_w{}_h{}_s{}.png",
            key.page, key.x, key.y, key.w, key.h, key.scale_milli
        )
    }
}
