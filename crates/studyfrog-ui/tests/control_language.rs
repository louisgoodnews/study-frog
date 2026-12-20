#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The language command of the control protocol (STORY-0332): `appearance language TAG|auto` parses to one write,
//! plans one language choice, refuses a tag that is not in the catalogue, and answers with the choice.

use serde_json::json;
use studyfrog_ui::control_cmd::{Class, Command, class_of};
use studyfrog_ui::control_parse::parse_words;
use studyfrog_ui::control_plan::plan_for;
use studyfrog_ui::control_reply::reply_line;
use studyfrog_ui::model::ui_language::LanguageMsg;
use studyfrog_ui::msg::Msg;
use studyfrog_ui::state::State;

#[test]
fn a_language_tag_is_one_write_that_chooses_it() {
    let cmd = parse_words("appearance language de").unwrap();
    assert_eq!(cmd, Command::Language(Some("de".to_owned())));
    assert_eq!(class_of(&cmd), Class::Write);
    let plan = plan_for(&State::default(), &cmd).unwrap();
    assert_eq!(
        plan,
        vec![vec![Msg::Language(LanguageMsg::Choose(Some(
            "de".to_owned()
        )))]]
    );
}

#[test]
fn auto_follows_the_operating_system() {
    let cmd = parse_words("appearance language auto").unwrap();
    assert_eq!(cmd, Command::Language(None));
    let plan = plan_for(&State::default(), &cmd).unwrap();
    assert_eq!(plan, vec![vec![Msg::Language(LanguageMsg::Choose(None))]]);
}

#[test]
fn a_tag_outside_the_catalogue_is_refused_with_the_choices() {
    let cmd = parse_words("appearance language xx").unwrap();
    let err = plan_for(&State::default(), &cmd).unwrap_err();
    assert!(err.contains("unknown language xx"), "{err}");
    assert!(err.starts_with("unknown language xx (auto, en, "), "{err}");
    assert!(err.contains(" de, "), "{err}");
}

#[test]
fn a_missing_tag_is_a_parse_error() {
    let err = parse_words("appearance language").unwrap_err();
    assert!(err.contains("needs a language tag or auto"), "{err}");
}

#[test]
fn the_answer_names_the_language_in_effect() {
    let cmd = parse_words("appearance language de").unwrap();
    let mut state = State::default();
    state.app.language = Some("de".to_owned());
    let line = reply_line(&json!(1), &state, &cmd, &None);
    assert!(line.contains("\"language\":\"de\""), "{line}");
    assert!(line.contains("\"follows_system\":false"), "{line}");
}
