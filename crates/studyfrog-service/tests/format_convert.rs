#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Card and question conversion with its log (STORY-0329): the answer text is kept, and each conversion is logged.

use studyfrog_core::convert::{blank_fields, card_to_question, question_to_card};
use studyfrog_core::idx::idx;
use studyfrog_core::items::Card;
use studyfrog_core::meta::Meta;
use studyfrog_core::stack::Stack;
use studyfrog_core::uid::Uid;
use studyfrog_service::format_compare::convert::{convert_card_logged, convert_question_logged};
use studyfrog_store::db::open_memory;
use studyfrog_store::format_fit::{conversion_count, item_first_tries};
use studyfrog_store::migrate::migrate;
use studyfrog_store::schema::MIGRATIONS;

fn card() -> Card {
    Card {
        meta: Meta {
            uid: Uid(42),
            title: "Ion".into(),
            tags: Vec::new(),
            aliases: Vec::new(),
            created: None,
            updated: None,
        },
        stack: idx::<Stack>(0),
        reversible: false,
        front: "What is an anion?".into(),
        back: "A negative ion".into(),
        hint: String::new(),
    }
}

#[test]
fn a_logged_card_to_question_keeps_the_answer_and_records_the_conversion() {
    let mut conn = open_memory().unwrap();
    migrate(&mut conn, MIGRATIONS).unwrap();
    let run = Some(Uid(7));
    let q = convert_card_logged(&conn, "chem", run, card(), blank_fields(), 100).unwrap();
    assert_eq!(q.reference, "A negative ion");
    assert_eq!(q.prompt, "What is an anion?");
    assert_eq!(conversion_count(&conn, "chem", Uid(42)).unwrap(), 1);
    let logged: (String, String, String) = conn
        .query_row(
            "SELECT from_format, to_format, run_uid FROM format_conversion",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .unwrap();
    assert_eq!(logged, ("card".into(), "question".into(), "7".into()));
}

#[test]
fn converting_back_is_logged_and_keeps_the_item_identity() {
    let mut conn = open_memory().unwrap();
    migrate(&mut conn, MIGRATIONS).unwrap();
    let q = convert_card_logged(&conn, "chem", None, card(), blank_fields(), 1).unwrap();
    let (back, _) = convert_question_logged(&conn, "chem", None, q, 2).unwrap();
    assert_eq!(back.back, "A negative ion");
    assert_eq!(back.meta.uid, Uid(42));
    assert_eq!(conversion_count(&conn, "chem", Uid(42)).unwrap(), 2);
    assert!(item_first_tries(&conn, "chem", Uid(42)).unwrap().is_empty());
}

#[test]
fn the_pure_conversion_round_trips_the_prompt_and_answer() {
    let c = card();
    let (again, _) = question_to_card(card_to_question(c.clone(), blank_fields()));
    assert_eq!((again.front, again.back), (c.front, c.back));
}
