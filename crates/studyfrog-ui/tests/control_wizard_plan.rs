#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The `wizard` plans checked against the state (STORY-0212, DEC-0053): a speech download names an index the wizard
//! lists, and any other index is refused before anything is sent.

use studyfrog_ui::control_cmd::Command;
use studyfrog_ui::control_cmd::wizard::{SpeechOp, WizardCmd};
use studyfrog_ui::control_plan::plan_for;
use studyfrog_ui::state::State;

fn download(index: usize) -> Command {
    Command::Wizard(WizardCmd::Speech(SpeechOp::Download(index)))
}

#[test]
fn a_download_with_no_listed_model_is_refused() {
    let state = State::default();
    let why = plan_for(&state, &download(0)).unwrap_err();
    assert!(why.contains("lists 0"), "{why}");
}

#[test]
fn a_download_index_past_an_empty_list_is_refused() {
    let state = State::default();
    assert!(plan_for(&state, &download(1)).is_err());
    assert!(plan_for(&state, &download(99)).is_err());
}

#[test]
fn the_other_wizard_words_need_no_listed_model() {
    let state = State::default();
    assert!(plan_for(&state, &Command::Wizard(WizardCmd::Start)).is_ok());
    assert!(plan_for(&state, &Command::Wizard(WizardCmd::Minilm)).is_ok());
}
