#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The `rehearse speech` control words (STORY-0322, STORY-0323): parsing and the limits on a recording length.

use studyfrog_ui::control_cmd::speech::SpeechCmd;
use studyfrog_ui::control_cmd::{Command, RehearseCmd};
use studyfrog_ui::control_parse::parse_request;

fn speech_of(line: &str) -> Result<SpeechCmd, String> {
    match parse_request(line) {
        Ok(req) => match req.cmd {
            Command::Rehearse(RehearseCmd::Speech(cmd)) => Ok(cmd),
            other => panic!("{line} is not a speech step: {other:?}"),
        },
        Err((_, why)) => Err(why),
    }
}

#[test]
fn press_and_release_parse() {
    assert_eq!(
        speech_of("rehearse speech press").unwrap(),
        SpeechCmd::Press
    );
    assert_eq!(
        speech_of("rehearse speech release").unwrap(),
        SpeechCmd::Release
    );
}

#[test]
fn record_takes_seconds_within_the_limits() {
    assert_eq!(
        speech_of("rehearse speech record 3").unwrap(),
        SpeechCmd::Record(3.0)
    );
    assert_eq!(
        speech_of("rehearse speech record 0.5").unwrap(),
        SpeechCmd::Record(0.5)
    );
    assert_eq!(
        speech_of("rehearse speech record 60").unwrap(),
        SpeechCmd::Record(60.0)
    );
}

#[test]
fn record_refuses_missing_and_out_of_range_seconds() {
    assert!(speech_of("rehearse speech record").is_err());
    assert!(speech_of("rehearse speech record 0.1").is_err());
    assert!(speech_of("rehearse speech record 61").is_err());
    assert!(speech_of("rehearse speech record soon").is_err());
}

#[test]
fn unknown_speech_step_is_refused() {
    let why = speech_of("rehearse speech hum").unwrap_err();
    assert!(why.contains("press, release, record"), "{why}");
}
