#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Wikilinks in the preview block model and their splitting.

use proptest::prelude::*;
use studyfrog_md::blocks::{Block, Link, parse_blocks};
use studyfrog_md::links::{Piece, split_wikilinks};

mod blocks_support;

use blocks_support::paragraph;

#[test]
fn wikilinks_become_link_spans_in_text_but_not_in_code() {
    let blocks = parse_blocks(
        "See [[Alpha]] and [[Beta#Part|the label]] and `[[Gamma]]`.\n\n```\n[[Delta]]\n```\n",
    );
    let spans = paragraph(&blocks, 0);
    let links: Vec<_> = spans
        .iter()
        .filter_map(|s| s.link.as_ref().map(|l| (l.clone(), s.text.as_str())))
        .collect();
    assert_eq!(
        links,
        [
            (Link::Wiki("Alpha".into()), "Alpha"),
            (Link::Wiki("Beta".into()), "the label")
        ]
    );
    assert!(
        spans
            .iter()
            .any(|s| s.text == "[[Gamma]]" && s.style.code && s.link.is_none()),
        "inline code is literal"
    );
    assert_eq!(
        blocks[1],
        Block::Code {
            lang: String::new(),
            text: "[[Delta]]\n".into(),
            tokens: Vec::new()
        }
    );
}

#[test]
fn wikilinks_inside_emphasis_keep_the_style_and_url_links_stay_urls() {
    let blocks = parse_blocks("**bold [[Linked]] text** and [site [[x]]](https://example.org)");
    let spans = paragraph(&blocks, 0);
    let linked = spans
        .iter()
        .find(|s| s.link == Some(Link::Wiki("Linked".into())))
        .unwrap();
    assert!(linked.style.bold);
    let url = spans
        .iter()
        .filter(|s| matches!(&s.link, Some(Link::Url(u)) if u == "https://example.org"))
        .map(|s| s.text.as_str())
        .collect::<String>();
    assert_eq!(
        url, "site [[x]]",
        "no wikilinks are made inside an ordinary link"
    );
}

#[test]
fn split_wikilinks_handles_escapes_and_junk() {
    assert_eq!(
        split_wikilinks("a [[B]] c [[D|e]]"),
        [
            Piece::Text("a "),
            Piece::Link {
                target: "B",
                shown: "B"
            },
            Piece::Text(" c "),
            Piece::Link {
                target: "D",
                shown: "e"
            }
        ]
    );
    assert_eq!(
        split_wikilinks("\\[[nope]] [[ ]] [[unclosed"),
        [Piece::Text("\\[[nope]] [[ ]] [[unclosed")]
    );
    assert!(split_wikilinks("").is_empty());
}

proptest! {
    #[test]
    fn text_without_double_brackets_is_never_split(text in "[a-z \\[\\]|#]{0,40}") {
        prop_assume!(!text.contains("[["));
        let pieces = split_wikilinks(&text);
        let expected: Vec<Piece> = if text.is_empty() { vec![] } else { vec![Piece::Text(&text)] };
        prop_assert_eq!(pieces, expected);
    }

    #[test]
    fn every_link_piece_is_well_formed(text in "[a-z \\[\\]|#\\\\]{0,60}") {
        let links = split_wikilinks(&text).into_iter().filter_map(|p| match p {
            Piece::Link { target, shown } => Some((target, shown)),
            Piece::Text(_) => None,
        }).collect::<Vec<_>>();
        prop_assert!(links.len() <= text.matches("[[").count());
        for (target, shown) in links {
            prop_assert!(!target.is_empty() && target == target.trim());
            prop_assert!(!shown.is_empty() && !target.contains(['[', ']']) && !shown.contains(['[', ']']));
        }
    }
}
