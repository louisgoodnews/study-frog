use proptest::prelude::*;
use studyfrog_md::blocks::parse_blocks;
use studyfrog_pdf::write::{
    LayoutHeading, LayoutItem, PageSize, default_layout_options, geometry::printable_width,
    layout_document,
};

proptest! {
    #[test]
    fn prop_no_rendered_line_exceeds_printable_width(
        words in prop::collection::vec("[a-zA-Z0-9_]{1,30}", 1..60),
        page_width in 300.0f32..700.0f32
    ) {
        let sentence = words.join(" ");
        let md = format!("# Random Heading\n\n{sentence}\n\n- List item with {sentence}");
        let blocks = parse_blocks(&md);

        let mut opts = default_layout_options();
        opts.geometry.size = PageSize::Custom(page_width, 800.0);
        let allowed_w = printable_width(&opts.geometry);

        let doc = layout_document(&blocks, &opts);
        for page in &doc.pages {
            for item in &page.items {
                match item {
                    LayoutItem::Text(l) | LayoutItem::Heading(LayoutHeading { line: l, .. }) => {
                        let line_w: f32 = l.runs.iter().map(|r| r.width).sum();
                        prop_assert!(
                            line_w <= allowed_w + 1.0,
                            "line width {} exceeds allowed {} (text: {:?})",
                            line_w, allowed_w, l.runs.iter().map(|r| &r.text).collect::<Vec<_>>()
                        );
                    }
                    _ => {}
                }
            }
        }
    }
}
