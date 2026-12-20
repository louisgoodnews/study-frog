#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Card and question conversion (STORY-0329): the answer text is kept, and a question's own fields survive a round trip.

use studyfrog_core::convert::{QuestionFields, blank_fields, card_to_question, question_to_card};
use studyfrog_core::idx::idx;
use studyfrog_core::items::{Card, DEFAULT_MIN_SCORE, Question};
use studyfrog_core::meta::Meta;
use studyfrog_core::stack::Stack;
use studyfrog_core::uid::Uid;

fn card() -> Card {
    Card {
        meta: Meta {
            uid: Uid(7),
            title: "Capital".into(),
            tags: vec!["geo".into()],
            aliases: Vec::new(),
            created: None,
            updated: None,
        },
        stack: idx::<Stack>(0),
        reversible: true,
        front: "Capital of France?".into(),
        back: "Paris".into(),
        hint: "Think of the country's capital city.".into(),
    }
}

fn question() -> Question {
    Question {
        meta: card().meta,
        stack: idx::<Stack>(0),
        prompt: "Capital of France?".into(),
        reference: "Paris".into(),
        accepted: vec!["Paris, France".into()],
        rubric: vec!["names the city".into()],
        min_score: 0.9,
        hint: "Think of the country's capital city.".into(),
    }
}

#[test]
fn card_becomes_question_keeping_the_answer_as_reference() {
    let q = card_to_question(card(), blank_fields());
    assert_eq!(q.prompt, "Capital of France?");
    assert_eq!(q.reference, "Paris");
    assert_eq!(q.meta.uid, Uid(7));
    assert_eq!(q.meta.tags, ["geo"]);
    assert_eq!(q.stack, idx::<Stack>(0));
    assert!(q.accepted.is_empty() && q.rubric.is_empty());
    assert_eq!(q.min_score, DEFAULT_MIN_SCORE);
}

#[test]
fn card_question_card_round_trip_keeps_the_prompt_and_answer() {
    let (c, fields) = question_to_card(card_to_question(card(), blank_fields()));
    assert_eq!(c.front, "Capital of France?");
    assert_eq!(c.back, "Paris");
    assert_eq!(c.meta.uid, Uid(7));
    assert!(!c.reversible);
    assert_eq!(fields, blank_fields());
}

#[test]
fn question_fields_survive_the_round_trip() {
    let (c, fields) = question_to_card(question());
    assert_eq!(fields.accepted, ["Paris, France"]);
    assert_eq!(fields.rubric, ["names the city"]);
    assert_eq!(fields.min_score, 0.9);
    let back = card_to_question(c, fields);
    assert_eq!(back, question());
}

#[test]
fn question_to_card_keeps_the_reference_as_the_back() {
    let mut q = question();
    q.reference = "Paris, France".into();
    let (c, _) = question_to_card(q);
    assert_eq!(c.back, "Paris, France");
}

#[test]
fn kept_fields_are_used_on_the_way_back() {
    let kept = QuestionFields {
        accepted: vec!["x".into()],
        rubric: Vec::new(),
        min_score: 0.5,
    };
    let q = card_to_question(card(), kept.clone());
    assert_eq!(q.accepted, kept.accepted);
    assert_eq!(q.min_score, 0.5);
}
