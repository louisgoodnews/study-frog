#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The preview block model.

use studyfrog_md::blocks::{Block, ListItem, Style, parse_blocks, plain_text};
use studyfrog_md::highlight::highlight;

mod blocks_support;

use blocks_support::paragraph;

#[test]
fn headings_paragraphs_rules_and_emphasis() {
    let blocks = parse_blocks("# Title\n\nSome **bold**, *italic*, ~~gone~~ and `code`.\n\n---\n");
    assert!(matches!(&blocks[0], Block::Heading { level: 1, .. }));
    assert_eq!(plain_text(paragraph(&blocks, 0)), "Title");
    let spans = paragraph(&blocks, 1);
    let find = |t: &str| spans.iter().find(|s| s.text == t).unwrap().style;
    assert!(find("bold").bold && find("italic").italic && find("gone").strike && find("code").code);
    assert!(!find("Some ").bold);
    assert_eq!(blocks[2], Block::Rule);
}

#[test]
fn lists_nest_and_task_items_carry_their_state() {
    let blocks =
        parse_blocks("- one\n- two\n  - nested\n\n3. three\n4. four\n\n- [x] done\n- [ ] todo\n");
    let Block::List { ordered, items, .. } = &blocks[0] else {
        panic!("{blocks:?}")
    };
    assert!(!ordered && items.len() == 2);
    assert!(matches!(
        &items[1].blocks[..],
        [Block::Paragraph(_), Block::List { .. }]
    ));
    let Block::List {
        ordered,
        start,
        items,
    } = &blocks[1]
    else {
        panic!()
    };
    assert_eq!((*ordered, *start, items.len()), (true, 3, 2));
    let Block::List { items, .. } = &blocks[2] else {
        panic!()
    };
    assert_eq!(
        items
            .iter()
            .map(|i: &ListItem| i.checked)
            .collect::<Vec<_>>(),
        [Some(true), Some(false)]
    );
}

#[test]
fn quotes_code_blocks_and_hard_breaks() {
    let blocks =
        parse_blocks("> quoted\n> text\n\n```rust\nlet x = 1;\n```\n\nline one  \nline two\n");
    let Block::Quote(inner) = &blocks[0] else {
        panic!()
    };
    assert_eq!(plain_text(paragraph(inner, 0)), "quoted text");
    assert_eq!(
        blocks[1],
        Block::Code {
            lang: "rust".into(),
            text: "let x = 1;\n".into(),
            tokens: highlight("rust", "let x = 1;\n")
        }
    );
    assert_eq!(plain_text(paragraph(&blocks, 2)), "line one\nline two");
}

#[test]
fn style_default_is_plain() {
    assert_eq!(
        Style::default(),
        Style {
            bold: false,
            italic: false,
            strike: false,
            code: false,
            underline: false,
            color: None,
        },
    );
}
