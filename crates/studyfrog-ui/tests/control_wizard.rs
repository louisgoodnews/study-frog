#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The `wizard` control words (STORY-0212, DEC-0053): parsing of the starts, the downloads and the speech choice.

use studyfrog_speech::choice::SpeechModel;
use studyfrog_ui::control_cmd::wizard::{SpeechOp, WizardCmd};
use studyfrog_ui::control_cmd::{Command, Request};
use studyfrog_ui::control_parse::parse_request;

fn wizard_of(line: &str) -> Result<WizardCmd, String> {
    match parse_request(line) {
        Ok(Request {
            cmd: Command::Wizard(cmd),
            ..
        }) => Ok(cmd),
        Ok(other) => panic!("{line} is not a wizard word: {:?}", other.cmd),
        Err((_, why)) => Err(why),
    }
}

#[test]
fn start_finish_and_the_downloads_parse() {
    assert_eq!(wizard_of("wizard start").unwrap(), WizardCmd::Start);
    assert_eq!(wizard_of("wizard finish").unwrap(), WizardCmd::Finish);
    assert_eq!(
        wizard_of("wizard minilm download").unwrap(),
        WizardCmd::Minilm
    );
    assert_eq!(wizard_of("wizard ollama pull").unwrap(), WizardCmd::Pull);
}

#[test]
fn a_download_needs_its_own_word() {
    assert!(wizard_of("wizard minilm").is_err());
    assert!(wizard_of("wizard ollama").is_err());
}

#[test]
fn speech_choose_and_download_parse() {
    assert_eq!(
        wizard_of("wizard speech choose whisper").unwrap(),
        WizardCmd::Speech(SpeechOp::Choose(SpeechModel::Whisper))
    );
    assert_eq!(
        wizard_of("wizard speech download 1").unwrap(),
        WizardCmd::Speech(SpeechOp::Download(1))
    );
}

#[test]
fn speech_words_refuse_unknown_models_and_bad_indexes() {
    assert!(wizard_of("wizard speech choose vosk").is_err());
    assert!(wizard_of("wizard speech download first").is_err());
    assert!(wizard_of("wizard speech").is_err());
}
