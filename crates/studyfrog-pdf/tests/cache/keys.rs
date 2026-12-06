use studyfrog_pdf::cache::{CropCacheKey, crop_cache_filename, make_crop_cache_key};
use studyfrog_pdf::crop::PdfCropAnchor;

#[test]
fn make_crop_cache_key_conversions() {
    let anchor = PdfCropAnchor {
        path: "notes/sample.pdf".to_string(),
        page: 4,
        x: 10.4,
        y: 20.6,
        w: 100.2,
        h: 200.7,
    };
    let key = make_crop_cache_key(&anchor, 1.5);
    assert_eq!(
        key,
        CropCacheKey {
            path: "notes/sample.pdf".to_string(),
            page: 4,
            x: 10,
            y: 21,
            w: 100,
            h: 201,
            scale_milli: 1500,
        }
    );

    let nan_anchor = PdfCropAnchor {
        path: "doc.pdf".to_string(),
        page: 1,
        x: f32::NAN,
        y: -5.0,
        w: 50.0,
        h: f32::INFINITY,
    };
    let key_clamped = make_crop_cache_key(&nan_anchor, -1.0);
    assert_eq!(key_clamped.x, 0);
    assert_eq!(key_clamped.y, 0);
    assert_eq!(key_clamped.scale_milli, 0);
}

#[test]
fn crop_cache_filename_deterministic() {
    let key = CropCacheKey {
        path: "textbooks/histology.pdf".to_string(),
        page: 84,
        x: 150,
        y: 220,
        w: 500,
        h: 480,
        scale_milli: 1000,
    };
    let filename = crop_cache_filename(&key);
    assert_eq!(
        filename,
        "textbooks_histology_pdf_p84_x150_y220_w500_h480_s1000.png"
    );

    let empty_key = CropCacheKey {
        path: String::new(),
        page: 1,
        x: 0,
        y: 0,
        w: 10,
        h: 10,
        scale_milli: 500,
    };
    assert_eq!(
        crop_cache_filename(&empty_key),
        "crop_p1_x0_y0_w10_h10_s500.png"
    );
}
