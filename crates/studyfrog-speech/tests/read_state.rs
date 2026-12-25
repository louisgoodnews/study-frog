//! The read-aloud control's state machine (STORY-0272). Pure: no runtime, no audio device.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use studyfrog_speech::model::ModelState;
use studyfrog_speech::read_state::{
    NO_VOICE_MESSAGE, ReadCommand, ReadEvent, ReadFailure, ReadState, disabled_reason, failure_of,
    next,
};
use studyfrog_speech::runner::SpeechError;
use studyfrog_speech::wav::{Clip, WavError};

fn clip() -> Clip {
    Clip {
        samples: vec![0; 2_400],
        sample_rate: 24_000,
    }
}

fn start(text: &str) -> ReadEvent {
    ReadEvent::Start {
        text: text.to_owned(),
        voice: ModelState::Installed,
    }
}

#[test]
fn a_press_with_the_voice_installed_starts_a_synthesis() {
    let (state, cmd) = next(&ReadState::Idle, start("The museum opens early."));
    assert_eq!(state, ReadState::Reading);
    assert_eq!(
        cmd,
        Some(ReadCommand::Synthesise("The museum opens early.".into()))
    );
}

#[test]
fn a_finished_synthesis_is_played_and_the_playing_end_returns_to_idle() {
    let (state, cmd) = next(&ReadState::Reading, ReadEvent::Synthesised(Ok(clip())));
    assert_eq!(state, ReadState::Playing);
    assert_eq!(cmd, Some(ReadCommand::Play(clip())));
    let (state, cmd) = next(&state, ReadEvent::Finished);
    assert_eq!(state, ReadState::Idle);
    assert_eq!(cmd, None);
}

#[test]
fn stop_ends_the_output_and_a_late_clip_is_never_queued() {
    let (state, cmd) = next(&ReadState::Reading, ReadEvent::Stop);
    assert_eq!(state, ReadState::Idle);
    assert_eq!(
        cmd,
        Some(ReadCommand::Stop),
        "the executor stops the output now"
    );
    let (state, cmd) = next(&state, ReadEvent::Synthesised(Ok(clip())));
    assert_eq!(state, ReadState::Idle);
    assert_eq!(
        cmd, None,
        "a clip that arrives after Stop is dropped, not played"
    );
}

#[test]
fn stop_while_playing_also_stops_the_output() {
    let (state, cmd) = next(&ReadState::Playing, ReadEvent::Stop);
    assert_eq!(state, ReadState::Idle);
    assert_eq!(cmd, Some(ReadCommand::Stop));
}

#[test]
fn a_second_press_while_reading_starts_nothing_new() {
    let (state, cmd) = next(&ReadState::Reading, start("again"));
    assert_eq!(state, ReadState::Reading);
    assert_eq!(cmd, None);
}

#[test]
fn a_missing_voice_gives_the_no_voice_state_with_a_message_and_no_error() {
    let voice = ModelState::Missing("model.onnx".into());
    assert_eq!(disabled_reason(&voice), Some(NO_VOICE_MESSAGE));
    let (state, cmd) = next(
        &ReadState::Idle,
        ReadEvent::Start {
            text: "The card text.".into(),
            voice,
        },
    );
    assert_eq!(state, ReadState::NoVoice, "a state, not a Failed error");
    assert_eq!(cmd, None, "the runtime is never started without the voice");
}

#[test]
fn a_model_missing_error_from_the_runner_is_the_no_voice_state() {
    let failure = failure_of(&SpeechError::ModelMissing("voices.bin".into()));
    assert_eq!(failure, ReadFailure::NoVoice);
    let (state, cmd) = next(&ReadState::Reading, ReadEvent::Synthesised(Err(failure)));
    assert_eq!(state, ReadState::NoVoice);
    assert_eq!(cmd, None);
}

#[test]
fn other_failures_show_a_message_and_the_text_is_kept_by_the_card() {
    let failure = failure_of(&SpeechError::Runtime("exit 1".into()));
    let (state, _) = next(&ReadState::Reading, ReadEvent::Synthesised(Err(failure)));
    match state {
        ReadState::Failed(message) => assert!(message.contains("exit 1"), "{message}"),
        other => panic!("expected Failed, got {other:?}"),
    }
}

#[test]
fn an_installed_voice_has_no_disabled_reason() {
    assert_eq!(disabled_reason(&ModelState::Installed), None);
}

#[test]
fn empty_text_starts_nothing() {
    let (state, cmd) = next(&ReadState::Idle, start("   "));
    assert_eq!(state, ReadState::Idle);
    assert_eq!(cmd, None);
}

#[test]
fn failure_of_maps_each_error_to_its_fluent_key() {
    let ReadFailure::Fault(bad_text) = failure_of(&SpeechError::BadText) else {
        panic!("expected Fault");
    };
    assert_eq!(bad_text.key, "speech-read-bad-text");
    assert!(bad_text.args.is_empty());

    let ReadFailure::Fault(runtime) = failure_of(&SpeechError::Runtime("exit 2".into())) else {
        panic!("expected Fault");
    };
    assert_eq!(runtime.key, "speech-read-failed");
    assert_eq!(runtime.args, vec![("reason", "exit 2".to_owned())]);

    let ReadFailure::Fault(wav) = failure_of(&SpeechError::Wav(WavError::NotRiff)) else {
        panic!("expected Fault");
    };
    assert_eq!(wav.key, "speech-read-wav-unreadable");
    assert!(wav.args.is_empty());
}
