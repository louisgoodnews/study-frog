//! The push-to-talk state flow, one event at a time (STORY-0324). Pure: no microphone and no model.

use studyfrog_speech::choice::SpeechModel;
use studyfrog_speech::ptt_state::{Finished, PttCommand, PttEvent, PttState, next};

const CHOSEN: SpeechModel = SpeechModel::Parakeet;

fn text(model: SpeechModel, fallback: bool) -> Finished {
    Finished::Text {
        text: "hello there".to_owned(),
        model,
        fallback,
    }
}

#[test]
fn a_press_from_idle_starts_recording() {
    let (state, command) = next(&PttState::Idle, PttEvent::Pressed, CHOSEN);
    assert_eq!(state, PttState::Recording);
    assert_eq!(command, Some(PttCommand::Start));
}

#[test]
fn a_release_while_recording_transcribes_with_the_chosen_model() {
    let (state, command) = next(&PttState::Recording, PttEvent::Released, CHOSEN);
    assert_eq!(state, PttState::Transcribing);
    assert_eq!(command, Some(PttCommand::Finish(CHOSEN)));
}

#[test]
fn a_press_while_recording_or_transcribing_is_ignored() {
    for busy in [PttState::Recording, PttState::Transcribing] {
        let (state, command) = next(&busy, PttEvent::Pressed, CHOSEN);
        assert_eq!(state, busy);
        assert_eq!(command, None);
    }
}

#[test]
fn a_release_without_a_recording_does_nothing() {
    let (state, command) = next(&PttState::Idle, PttEvent::Released, CHOSEN);
    assert_eq!(state, PttState::Idle);
    assert_eq!(command, None);
}

#[test]
fn a_transcript_shows_its_text_and_the_model_in_use() {
    let (state, command) = next(
        &PttState::Transcribing,
        PttEvent::Finished(text(SpeechModel::Parakeet, false)),
        CHOSEN,
    );
    assert_eq!(
        state,
        PttState::Done {
            text: "hello there".to_owned(),
            model: SpeechModel::Parakeet,
            fallback: false,
        }
    );
    assert_eq!(command, None);
}

#[test]
fn a_fallback_transcript_keeps_the_fallback_flag() {
    let (state, _) = next(
        &PttState::Transcribing,
        PttEvent::Finished(text(SpeechModel::Whisper, true)),
        CHOSEN,
    );
    assert!(matches!(
        state,
        PttState::Done {
            model: SpeechModel::Whisper,
            fallback: true,
            ..
        }
    ));
}

#[test]
fn a_short_recording_ends_as_too_short_with_no_text() {
    let (state, _) = next(
        &PttState::Transcribing,
        PttEvent::Finished(Finished::TooShort),
        CHOSEN,
    );
    assert_eq!(state, PttState::TooShort);
}

#[test]
fn a_failed_start_shows_its_message() {
    let (state, command) = next(
        &PttState::Recording,
        PttEvent::Started(Err("no microphone".to_owned())),
        CHOSEN,
    );
    assert_eq!(state, PttState::Failed("no microphone".to_owned()));
    assert_eq!(command, None);
}

#[test]
fn a_failed_transcription_is_failed_not_idle() {
    let (state, _) = next(
        &PttState::Transcribing,
        PttEvent::Finished(Finished::Failed("runtime exited".to_owned())),
        CHOSEN,
    );
    assert_eq!(state, PttState::Failed("runtime exited".to_owned()));
}

#[test]
fn a_new_press_after_a_result_starts_again() {
    for done in [
        PttState::Done {
            text: "x".to_owned(),
            model: CHOSEN,
            fallback: false,
        },
        PttState::Failed("x".to_owned()),
        PttState::TooShort,
    ] {
        let (state, command) = next(&done, PttEvent::Pressed, CHOSEN);
        assert_eq!(state, PttState::Recording);
        assert_eq!(command, Some(PttCommand::Start));
    }
}

#[test]
fn a_started_event_while_recording_keeps_recording() {
    let (state, command) = next(&PttState::Recording, PttEvent::Started(Ok(())), CHOSEN);
    assert_eq!(state, PttState::Recording);
    assert_eq!(command, None);
}
