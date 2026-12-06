use std::sync::Arc;

use studyfrog_md::blocks::parse_blocks;
use studyfrog_pdf::doc::pdf_info;
use studyfrog_pdf::text::pdf_page_text;
use studyfrog_pdf::write::{default_layout_options, export_markdown_to_pdf};

#[test]
fn text_extraction_round_trip_via_pdf_oxide() {
    let md = "# Biology Notes\n\nPhotosynthesis converts light into chemical energy.\n\n- Chloroplasts contain chlorophyll\n- Cellular respiration produces ATP\n";
    let blocks = parse_blocks(md);
    let opts = default_layout_options();

    let pdf_bytes = export_markdown_to_pdf(&blocks, &opts).unwrap();
    let arc_bytes = Arc::new(pdf_bytes);

    let page_text = pdf_page_text(&arc_bytes, 0).unwrap();
    let extracted = &page_text.text;

    for word in [
        "Biology",
        "Notes",
        "Photosynthesis",
        "light",
        "chemical",
        "Chloroplasts",
        "chlorophyll",
        "respiration",
    ] {
        assert!(
            extracted.contains(word),
            "expected word '{word}' in extracted text:\n{extracted}"
        );
    }

    let info = pdf_info(&arc_bytes).unwrap();
    assert_eq!(info.page_count, 1);
    assert_eq!(info.title.as_deref(), Some("Biology Notes"));
}
