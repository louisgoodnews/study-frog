use std::sync::Arc;

use studyfrog_md::blocks::parse_blocks;
use studyfrog_pdf::doc::pdf_info;
use studyfrog_pdf::text::pdf_all_text;
use studyfrog_pdf::write::{PageSize, default_layout_options, export_markdown_to_pdf};

#[test]
fn multi_page_note_stress_and_structure() {
    let mut md = String::from("# Comprehensive Study Guide\n\n[TOC]\n\n");
    for i in 1..=12 {
        md.push_str(&format!("## Section {i}\n\n"));
        md.push_str("Lorem ipsum dolor sit amet, consectetur adipiscing elit. Sed do eiusmod tempor incididunt ut labore et dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation ullamco laboris nisi ut aliquip ex ea commodo consequat.\n\n");
        md.push_str("```rust\nfn calculate(x: i32) -> i32 {\n    x * 2 + 1\n}\n```\n\n");
        md.push_str("| Col A | Col B |\n| --- | --- |\n| Value 1 | Value 2 |\n\n");
    }

    let blocks = parse_blocks(&md);
    let mut opts = default_layout_options();
    opts.geometry.size = PageSize::Letter;
    opts.vault_name = Some("MedicineVault".to_string());

    let pdf_bytes = export_markdown_to_pdf(&blocks, &opts).unwrap();
    let arc_bytes = Arc::new(pdf_bytes);

    let info = pdf_info(&arc_bytes).unwrap();
    assert!(
        info.page_count >= 3,
        "multi-page document has {} pages",
        info.page_count
    );

    let all_pages = pdf_all_text(&arc_bytes).unwrap();
    assert_eq!(all_pages.len(), info.page_count);

    let page2 = &all_pages[1].text;
    assert!(
        page2.contains("Page 2 of") || page2.contains("Section"),
        "page 2 has header or footer: {page2}"
    );
}
