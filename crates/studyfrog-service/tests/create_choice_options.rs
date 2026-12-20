#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Option lines must agree with the answer type, and the dialog's template is a choice from the start (EPIC-072, STORY-0223).

mod create_choice_common;

use create_choice_common::*;

use std::fs;

use studyfrog_md::choice::parse_choice;
use studyfrog_md::parse::parse_doc;
use studyfrog_service::create_more::{NewItem, NewKind, create_item};

#[test]
fn options_disagree_with_open_text_and_a_single_choice_needs_exactly_one_correct() {
    let (_d, mut s) = vault("disagree");
    make_stack(&mut s);
    let open = "Q\n\n- [x] a\n- [ ] b";
    // Open text needs a reference answer, so the option lines are the only thing that can disagree here.
    let q = NewItem {
        hint: "",
        answer: "a",
        ..item(NewKind::Question, "o", open, Some("open"), Some("french"))
    };
    let why = refusal(create_item(&mut s, &q, ids(2)).map(drop));
    assert!(why.contains("does not match the answer type open"), "{why}");
    let two_correct = "Q\n\n- [x] a\n- [x] b";
    let q = item(
        NewKind::Question,
        "s",
        two_correct,
        Some("single"),
        Some("french"),
    );
    let why = refusal(create_item(&mut s, &q, ids(3)).map(drop));
    assert!(
        why.contains("does not match the answer type single"),
        "{why}"
    );
}

#[test]
fn the_option_template_the_dialog_writes_is_a_parseable_choice_item() {
    let (d, mut s) = vault("template");
    make_stack(&mut s);
    let template = "Pick one\n\n- [ ] Option 1\n- [x] Option 2";
    let q = item(
        NewKind::Question,
        "t",
        template,
        Some("single"),
        Some("french"),
    );
    let made = create_item(&mut s, &q, ids(2)).unwrap().1;
    let doc = parse_doc(&fs::read_to_string(d.0.join(&made.path)).unwrap()).unwrap();
    let block = parse_choice(&prompt_of(&doc)).expect("a template is a choice from the start");
    assert_eq!(block.options.len(), 2);
}
