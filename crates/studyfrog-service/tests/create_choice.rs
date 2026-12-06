#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Creating a choice question (EPIC-072, STORY-0223): the answer type goes to the front matter, the option lines
//! must agree with it, and the written file reads back as a choice item.

mod create_choice_common;

use create_choice_common::*;

use std::fs;

use studyfrog_md::choice::{correct_count, parse_choice};
use studyfrog_md::extra::extra_value;
use studyfrog_md::parse::parse_doc;
use studyfrog_service::create_more::{NewKind, create_item};

#[test]
fn a_single_choice_question_is_written_with_its_answer_type_and_reads_back_as_a_choice() {
    let (d, mut s) = vault("single");
    make_stack(&mut s);
    let body = "Which organelle makes ATP?\n\n- [ ] Ribosome\n- [x] Mitochondrion";
    let q = item(
        NewKind::Question,
        "atp",
        body,
        Some("single"),
        Some("french"),
    );
    let made = create_item(&mut s, &q, ids(2)).unwrap().1;
    let doc = parse_doc(&fs::read_to_string(d.0.join(&made.path)).unwrap()).unwrap();
    assert_eq!(extra_value(&doc, "answer_type").as_deref(), Some("single"));
    let block = parse_choice(&prompt_of(&doc)).expect("the saved body is a choice");
    assert_eq!(correct_count(&block), 1);
    assert_eq!(block.options.len(), 2);
}

#[test]
fn a_multiple_select_question_needs_two_or_more_correct_options() {
    let (_d, mut s) = vault("multi");
    make_stack(&mut s);
    let one_correct = "Pick\n\n- [ ] a\n- [x] b";
    let q = item(
        NewKind::Question,
        "m",
        one_correct,
        Some("multiple"),
        Some("french"),
    );
    let why = refusal(create_item(&mut s, &q, ids(2)).map(drop));
    assert!(
        why.contains("does not match the answer type multiple"),
        "{why}"
    );
    let two = "Pick\n\n- [x] a\n- [x] b\n- [ ] c";
    let q = item(
        NewKind::Question,
        "m2",
        two,
        Some("multiple"),
        Some("french"),
    );
    assert!(create_item(&mut s, &q, ids(3)).is_ok());
}
