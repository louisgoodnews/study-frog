#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The trash commands of the control protocol (STORY-0327): words, class, plan and the list answer.

use studyfrog_ui::control_cmd::{Class, Command, TrashCmd, class_of};
use studyfrog_ui::control_parse::parse_words;
use studyfrog_ui::control_plan::plan_for;
use studyfrog_ui::control_reply::trash::list_json;
use studyfrog_ui::msg::Msg;
use studyfrog_ui::state::State;
use studyfrog_ui::trash_ui::{TrashMsg, TrashRow};

/// One trashed entry with the given id.
fn row(id: &str) -> TrashRow {
    TrashRow {
        id: id.to_owned(),
        paths: "notes/a.md".to_owned(),
        deleted: "2026-12-01".to_owned(),
        days_left: 11,
    }
}

#[test]
fn the_words_name_each_trash_operation() {
    assert_eq!(
        parse_words("trash list").unwrap(),
        Command::Trash(TrashCmd::List)
    );
    assert_eq!(
        parse_words("trash restore e1").unwrap(),
        Command::Trash(TrashCmd::Restore("e1".into()))
    );
    assert_eq!(
        parse_words("trash delete e1").unwrap(),
        Command::Trash(TrashCmd::DeleteForever("e1".into()))
    );
    assert_eq!(
        parse_words("trash empty").unwrap(),
        Command::Trash(TrashCmd::Empty)
    );
    assert!(
        parse_words("trash restore").is_err(),
        "an entry id is needed"
    );
    assert!(parse_words("trash shred e1").is_err());
}

#[test]
fn delete_and_empty_are_destructive_and_restore_writes() {
    assert_eq!(class_of(&Command::Trash(TrashCmd::List)), Class::Read);
    assert_eq!(
        class_of(&Command::Trash(TrashCmd::Restore("e1".into()))),
        Class::Write
    );
    assert_eq!(
        class_of(&Command::Trash(TrashCmd::DeleteForever("e1".into()))),
        Class::Destructive
    );
    assert_eq!(
        class_of(&Command::Trash(TrashCmd::Empty)),
        Class::Destructive
    );
}

#[test]
fn a_listing_is_requested_and_an_unknown_entry_is_refused() {
    let mut state = State::default();
    let plan = plan_for(&state, &Command::Trash(TrashCmd::List)).unwrap();
    assert!(matches!(plan[0][0], Msg::Trash(TrashMsg::Refresh)));

    state.trash.rows = Some(vec![row("e1")]);
    assert!(plan_for(&state, &Command::Trash(TrashCmd::Restore("e9".into()))).is_err());
    let plan = plan_for(&state, &Command::Trash(TrashCmd::Restore("e1".into()))).unwrap();
    assert!(matches!(&plan[0][0], Msg::Trash(TrashMsg::Restore(id)) if id == "e1"));
}

#[test]
fn the_list_answer_is_null_until_read_then_names_each_entry() {
    let mut state = State::default();
    assert!(list_json(&state)["trash"].is_null());
    state.trash.rows = Some(vec![row("e1")]);
    let answer = list_json(&state);
    assert_eq!(answer["trash"][0]["id"], "e1");
    assert_eq!(answer["trash"][0]["days_left"], 11);
}
