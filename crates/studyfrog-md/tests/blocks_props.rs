#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Property tests of the preview block model: parsing never panics and keeps the visible text.

use proptest::prelude::*;
use studyfrog_md::blocks::{Block, parse_blocks, plain_text};

proptest! {
    #[test]
    fn parsing_never_panics_and_keeps_the_visible_text(text in "[a-zA-Z .,\n#*_`>\\[\\]-]{0,120}") {
        // A link shows its title and drops its `#section`, so a `#` next to a link is not visible text.
        prop_assume!(!(text.contains("[[") && text.contains('#')));
        let blocks = parse_blocks(&text);
        fn collect(blocks: &[Block], out: &mut String) {
            for b in blocks {
                match b {
                    Block::Heading { spans, .. } | Block::Paragraph(spans) => out.push_str(&plain_text(spans)),
                    Block::Code { lang, text, .. } => {
                        out.push_str(lang);
                        out.push_str(text);
                    }
                    Block::Quote(inner) => collect(inner, out),
                    Block::List { items, .. } => items.iter().for_each(|i| {
                        if let Some(m) = &i.marker {
                            out.push_str(m);
                        }
                        collect(&i.blocks, out);
                    }),
                    Block::Rule | Block::Toc => {}
                    Block::Table { header, rows, .. } => {
                        for cell in header.iter().chain(rows.iter().flatten()) {
                            out.push_str(&plain_text(cell));
                        }
                    }
                }
            }
        }
        let mut seen = String::new();
        collect(&blocks, &mut seen);
        let letters = |s: &str| s.chars().filter(|c| c.is_alphanumeric()).collect::<Vec<_>>();
        // (No parentheses in the alphabet: a link destination such as `[](a)` is not visible text.)
        // Everything alphanumeric the author wrote is still on screen, in order.
        prop_assert_eq!(letters(&seen), letters(&text));
    }
}
