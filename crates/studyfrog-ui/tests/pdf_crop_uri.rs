#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Crop links: a `source:` URI with a page and a box parses into a crop anchor, and other links do not.

use studyfrog_pdf::crop::parse_pdf_crop_uri;

#[test]
fn jump_button_rendering_condition_based_on_source_uris() {
    // Valid standard crop URI
    let uri = "textbooks/histology.pdf#page=84&bbox=150.0,220.0,500.0,480.0";
    let anchor = parse_pdf_crop_uri(uri).expect("valid crop URI should parse");
    assert_eq!(anchor.path, "textbooks/histology.pdf");
    assert_eq!(anchor.page, 84);
    assert_eq!(
        (anchor.x, anchor.y, anchor.w, anchor.h),
        (150.0, 220.0, 500.0, 480.0)
    );

    // Valid URI with "source:" prefix and quotes
    let uri_prefixed = "\"source: lectures/anatomy.pdf#page=12&bbox=10,20,30,40\"";
    let anchor2 = parse_pdf_crop_uri(uri_prefixed).expect("prefixed URI should parse");
    assert_eq!(anchor2.path, "lectures/anatomy.pdf");
    assert_eq!(anchor2.page, 12);
    assert_eq!(
        (anchor2.x, anchor2.y, anchor2.w, anchor2.h),
        (10.0, 20.0, 30.0, 40.0)
    );

    // Non-crop standard source links must not parse into crop anchors
    assert!(parse_pdf_crop_uri("textbooks/histology.pdf#page=84").is_none());
    assert!(parse_pdf_crop_uri("textbooks/histology.pdf").is_none());
    assert!(parse_pdf_crop_uri("").is_none());
    assert!(parse_pdf_crop_uri("notes/summary.md").is_none());

    // Malformed bboxes with negative dimensions or non-numbers
    assert!(parse_pdf_crop_uri("doc.pdf#page=1&bbox=0,0,-5,10").is_none());
    assert!(parse_pdf_crop_uri("doc.pdf#page=1&bbox=foo,bar,10,20").is_none());
}
