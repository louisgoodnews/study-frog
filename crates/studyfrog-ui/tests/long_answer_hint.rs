#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! STORY-0329: the creation menu suggests the other format for a long answer.

mod common;

use common::views::{harness, open_model};
use egui_kittest::kittest::Queryable;
use studyfrog_service::create_more::NewKind;
use studyfrog_ui::modal::{Field, ModalMsg};
use studyfrog_ui::model::apply;
use studyfrog_ui::msg::Msg;

fn dialog(kind: NewKind, answer: String) -> studyfrog_ui::model::Model {
    let mut m = open_model();
    apply(&mut m, Msg::Modal(ModalMsg::OpenCreate));
    apply(&mut m, Msg::Modal(ModalMsg::SetKind(kind)));
    apply(
        &mut m,
        Msg::Modal(ModalMsg::Edit(Field::Title, "Topic".into())),
    );
    apply(&mut m, Msg::Modal(ModalMsg::Edit(Field::Answer, answer)));
    m
}

#[test]
fn a_long_card_back_suggests_a_question_and_a_short_one_does_not() {
    let long = "word ".repeat(120);
    let mut h = harness(dialog(NewKind::Card, long));
    h.run_steps(4);
    assert!(h.query_by_label_contains("too long for a card").is_some());

    let mut h = harness(dialog(NewKind::Card, "short answer".into()));
    h.run_steps(4);
    assert!(h.query_by_label_contains("too long for a card").is_none());
}

#[test]
fn a_long_question_reference_suggests_a_card() {
    let mut h = harness(dialog(NewKind::Question, "word ".repeat(120)));
    h.run_steps(4);
    assert!(
        h.query_by_label_contains("too long for a question")
            .is_some()
    );
}
