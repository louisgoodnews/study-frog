use studyfrog_md::blocks::parse_blocks;
use studyfrog_pdf::write::{LayoutItem, default_layout_options, layout_document};

#[test]
fn golden_layout_headings_paragraphs_and_rules() {
    let md = "# Title\n\n## Subtitle\n\nA regular paragraph with **bold**, *italic*, and `code`.\n\n---\n\n> A quoted thought.";
    let blocks = parse_blocks(md);
    let opts = default_layout_options();
    let paged = layout_document(&blocks, &opts);

    assert_eq!(paged.pages.len(), 1);
    assert_eq!(paged.title.as_deref(), Some("Title"));
    assert_eq!(paged.headings.len(), 2);
    assert_eq!(paged.headings[0].title, "Title");
    assert_eq!(paged.headings[0].level, 1);
    assert_eq!(paged.headings[1].title, "Subtitle");
    assert_eq!(paged.headings[1].level, 2);

    let has_rule = paged.pages[0]
        .items
        .iter()
        .any(|i| matches!(i, LayoutItem::Rule(_)));
    let has_quote = paged.pages[0]
        .items
        .iter()
        .any(|i| matches!(i, LayoutItem::QuoteBar(_)));
    assert!(has_rule, "horizontal rule laid out");
    assert!(has_quote, "quote bar laid out");
}

#[test]
fn golden_layout_tables_lists_and_tasks() {
    let md = r#"
- [ ] First task
- [x] Completed task
- Normal bullet

1. Ordered item one
2. Ordered item two

| Header A | Header B |
| :--- | :---: |
| Left val | Centered |
"#;
    let blocks = parse_blocks(md);
    let opts = default_layout_options();
    let paged = layout_document(&blocks, &opts);

    assert_eq!(paged.pages.len(), 1);
    let page = &paged.pages[0];

    let checkboxes: Vec<_> = page
        .items
        .iter()
        .filter_map(|i| match i {
            LayoutItem::TaskCheckbox(c) => Some(c.checked),
            _ => None,
        })
        .collect();
    assert_eq!(checkboxes, vec![false, true]);

    let has_table = page.items.iter().any(|i| matches!(i, LayoutItem::Table(_)));
    assert!(has_table, "table laid out");
}

#[test]
fn golden_layout_code_blocks_highlighting() {
    let md = "```rust\nfn main() {\n    let answer = 42;\n}\n```";
    let blocks = parse_blocks(md);
    let opts = default_layout_options();
    let paged = layout_document(&blocks, &opts);

    let code_box = paged.pages[0]
        .items
        .iter()
        .find_map(|i| match i {
            LayoutItem::CodeBox(cb) => Some(cb),
            _ => None,
        })
        .expect("code box item exists");
    assert_eq!(code_box.lang, "rust");
    assert!(!code_box.lines.is_empty());
}
