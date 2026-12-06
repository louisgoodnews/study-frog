use studyfrog_pdf::crop::{PdfCropAnchor, format_pdf_crop_uri, parse_pdf_crop_uri};

#[test]
fn format_and_parse_exact_prompt_uri() {
    let raw = "textbooks/histology.pdf#page=84&bbox=150.0,220.0,500.0,480.0";
    let anchor = parse_pdf_crop_uri(raw).expect("should parse valid URI");
    assert_eq!(
        anchor,
        PdfCropAnchor {
            path: "textbooks/histology.pdf".to_string(),
            page: 84,
            x: 150.0,
            y: 220.0,
            w: 500.0,
            h: 480.0,
        }
    );
    let formatted = format_pdf_crop_uri(&anchor);
    assert_eq!(formatted, raw);
}

#[test]
fn roundtrip_format_and_parse() {
    let anchor = PdfCropAnchor {
        path: "notes/diagram.pdf".to_string(),
        page: 3,
        x: 12.5,
        y: 45.25,
        w: 100.0,
        h: 200.75,
    };
    let formatted = format_pdf_crop_uri(&anchor);
    let parsed = parse_pdf_crop_uri(&formatted).expect("should parse formatted uri");
    assert_eq!(anchor, parsed);
}

#[test]
fn parse_frontmatter_prefix_and_quotes() {
    let uri1 = "source: textbooks/histology.pdf#page=84&bbox=150.0,220.0,500.0,480.0";
    let parsed1 = parse_pdf_crop_uri(uri1).expect("should strip source: prefix");
    assert_eq!(parsed1.page, 84);

    let uri2 = "\"textbooks/histology.pdf#page=84&bbox=150.0,220.0,500.0,480.0\"";
    let parsed2 = parse_pdf_crop_uri(uri2).expect("should strip quotes");
    assert_eq!(parsed2.path, "textbooks/histology.pdf");

    let uri3 = "  source: 'docs/test.pdf#page=1&bbox=0.0,0.0,10.0,20.0' ";
    let parsed3 = parse_pdf_crop_uri(uri3).expect("should strip quotes and source:");
    assert_eq!(parsed3.path, "docs/test.pdf");
    assert_eq!(parsed3.page, 1);
}

#[test]
fn parse_param_order_independence_and_integers() {
    let uri = "paper.pdf#bbox=150,220,500,480&page=42";
    let parsed = parse_pdf_crop_uri(uri).expect("should parse reversed order and integer coords");
    assert_eq!(parsed.page, 42);
    assert_eq!(parsed.x, 150.0);
    assert_eq!(parsed.y, 220.0);
    assert_eq!(parsed.w, 500.0);
    assert_eq!(parsed.h, 480.0);
}

#[test]
fn parse_invalid_uris() {
    assert!(parse_pdf_crop_uri("").is_none());
    assert!(parse_pdf_crop_uri("no_fragment.pdf").is_none());
    assert!(parse_pdf_crop_uri("#page=1&bbox=0,0,10,10").is_none());
    assert!(parse_pdf_crop_uri("doc.pdf#page=abc&bbox=0,0,10,10").is_none());
    assert!(parse_pdf_crop_uri("doc.pdf#bbox=0,0,10,10").is_none());
    assert!(parse_pdf_crop_uri("doc.pdf#page=1").is_none());
    assert!(parse_pdf_crop_uri("doc.pdf#page=1&bbox=0,0,10").is_none());
    assert!(parse_pdf_crop_uri("doc.pdf#page=1&bbox=0,0,10,10,10").is_none());
    assert!(parse_pdf_crop_uri("doc.pdf#page=1&bbox=0,0,-10,10").is_none());
    assert!(parse_pdf_crop_uri("doc.pdf#page=1&bbox=0,0,10,-10").is_none());
    assert!(parse_pdf_crop_uri("doc.pdf#page=1&bbox=NaN,0,10,10").is_none());
}
