use studyfrog_pdf::cache::{
    cache_get_or_rasterize, cache_len, new_crop_cache, raster_crop_from_pixels,
    raster_crop_from_png, raster_crop_to_pixels, raster_crop_to_png, rasterize_crop,
};
use studyfrog_pdf::crop::PdfCropAnchor;

use crate::common::{bytes, three};
use crate::sample_crop;

#[test]
fn raster_crop_pixels_and_png_roundtrip() {
    let crop = sample_crop(128, 4, 4);
    let px = raster_crop_to_pixels(&crop);
    assert_eq!(px.width, 4);
    assert_eq!(px.height, 4);
    let crop2 = raster_crop_from_pixels(px);
    assert_eq!(crop, crop2);

    let png_bytes = raster_crop_to_png(&crop).expect("PNG encoding should succeed");
    assert!(!png_bytes.is_empty());
    let decoded = raster_crop_from_png(&png_bytes).expect("PNG decoding should succeed");
    assert_eq!(decoded.width, crop.width);
    assert_eq!(decoded.height, crop.height);
    assert_eq!(decoded.rgba, crop.rgba);
}

#[test]
fn rasterize_crop_and_cache_integration() {
    let pdf = bytes(three());
    let anchor = PdfCropAnchor {
        path: "three.pdf".to_string(),
        page: 1,
        x: 50.0,
        y: 50.0,
        w: 100.0,
        h: 80.0,
    };

    let crop = rasterize_crop(&pdf, &anchor, 1.0).expect("rasterize should succeed");
    assert!(crop.width > 0 && crop.height > 0);
    assert_eq!(crop.rgba.len(), (crop.width * crop.height * 4) as usize);

    // Page 0 error
    let bad_anchor = PdfCropAnchor {
        page: 0,
        ..anchor.clone()
    };
    assert!(rasterize_crop(&pdf, &bad_anchor, 1.0).is_err());

    // Cache miss followed by hit
    let mut cache = new_crop_cache(2);
    let c1 =
        cache_get_or_rasterize(&mut cache, &pdf, &anchor, 1.0).expect("should rasterize on miss");
    assert_eq!(cache_len(&cache), 1);
    assert_eq!(c1, crop);

    let c2 = cache_get_or_rasterize(&mut cache, &pdf, &anchor, 1.0).expect("should hit from cache");
    assert_eq!(cache_len(&cache), 1);
    assert_eq!(c2, crop);
}
