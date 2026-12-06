use studyfrog_pdf::crop::{
    PdfCropAnchor, crop_rect_area, is_valid_crop_anchor, is_valid_crop_rect,
};

#[test]
fn validation_helpers_and_area() {
    assert!(is_valid_crop_rect(0.0, 0.0, 100.0, 50.0));
    assert!(!is_valid_crop_rect(-1.0, 0.0, 100.0, 50.0));
    assert!(!is_valid_crop_rect(0.0, 0.0, 0.0, 50.0));
    assert!(!is_valid_crop_rect(0.0, 0.0, 100.0, -5.0));
    assert!(!is_valid_crop_rect(f32::NAN, 0.0, 100.0, 50.0));

    let anchor = PdfCropAnchor {
        path: "book.pdf".to_string(),
        page: 1,
        x: 10.0,
        y: 20.0,
        w: 30.0,
        h: 40.0,
    };
    assert!(is_valid_crop_anchor(&anchor));
    assert_eq!(crop_rect_area(anchor.w, anchor.h), 1200.0);

    let invalid_page = PdfCropAnchor {
        page: 0,
        ..anchor.clone()
    };
    assert!(!is_valid_crop_anchor(&invalid_page));

    let invalid_path = PdfCropAnchor {
        path: "   ".to_string(),
        ..anchor
    };
    assert!(!is_valid_crop_anchor(&invalid_path));
}
