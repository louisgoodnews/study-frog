#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The hint of a card or question (STORY-0326): read back unchanged, and an unhinted file is left alone.

use studyfrog_md::doc::Doc;
use studyfrog_md::hint::{hint_of, with_hint};
use studyfrog_md::parse::parse_doc;
use studyfrog_md::render::render_doc;

const ID: &str = "01JABCDEF0123456789ABCDEFG";

fn card_text(extra: &str) -> String {
    format!("---\nid: {ID}\nkind: card\ntitle: Capital\n{extra}---\nWhat?\n???\nParis\n")
}

#[test]
fn an_unhinted_card_loads_and_renders_unchanged() {
    let text = card_text("");
    let doc = parse_doc(&text).unwrap();
    assert_eq!(hint_of(&doc), "");
    assert_eq!(render_doc(&with_hint(&doc, "")).unwrap(), text);
}

#[test]
fn a_hint_round_trips_through_the_file() {
    let doc = parse_doc(&card_text("")).unwrap();
    let hinted = with_hint(&doc, "Think of the river.\n\nSecond line");
    let text = render_doc(&hinted).unwrap();
    let back = parse_doc(&text).unwrap();
    assert_eq!(hint_of(&back), "Think of the river.\n\nSecond line");
    assert_eq!(back, hinted);
}

#[test]
fn clearing_the_hint_removes_its_block() {
    let doc = parse_doc(&card_text("")).unwrap();
    let hinted = with_hint(&doc, "A hint");
    let cleared = with_hint(&hinted, "  ");
    assert_eq!(hint_of(&cleared), "");
    assert_eq!(render_doc(&cleared).unwrap(), render_doc(&doc).unwrap());
    assert!(matches!(cleared, Doc::Card(_)));
}
