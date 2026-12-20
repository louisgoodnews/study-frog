//! Push-to-talk through a fake recorder and a fake adapter (STORY-0324): the event each command produces, and the flow.

mod ptt_common;

use studyfrog_speech::choice::SpeechModel;
use studyfrog_speech::ptt_perform::perform;
use studyfrog_speech::ptt_state::{PttCommand, PttEvent, PttState};
use studyfrog_speech::stt_error::SttError;
use studyfrog_speech::stt_fault::fault_of;

use ptt_common::{CHOSEN, FakeRecorder, adapter, recorder, step, transcript, wav_file};

#[test]
fn a_start_command_starts_the_recorder_and_reports_success() {
    let mut rec = recorder(Ok(None));
    let mut tr = adapter(Ok(transcript(false)));
    let event = perform(PttCommand::Start, &mut rec, &mut tr);
    assert_eq!(event, PttEvent::Started(Ok(())));
    assert_eq!(rec.stops, 0);
}

#[test]
fn a_start_error_reaches_the_button_as_a_failure() {
    let mut rec = FakeRecorder {
        start: Err("no microphone".to_owned()),
        stop: Ok(None),
        stops: 0,
    };
    let mut tr = adapter(Ok(transcript(false)));
    let state = step(&PttState::Idle, PttEvent::Pressed, &mut rec, &mut tr);
    assert_eq!(state, PttState::Failed("no microphone".to_owned()));
    assert_eq!(tr.calls, 0);
}

#[test]
fn a_short_recording_is_discarded_and_never_transcribed() {
    let mut rec = recorder(Ok(None));
    let mut tr = adapter(Ok(transcript(false)));
    let state = step(&PttState::Recording, PttEvent::Released, &mut rec, &mut tr);
    assert_eq!(state, PttState::TooShort);
    assert_eq!(rec.stops, 1);
    assert_eq!(tr.calls, 0);
}

#[test]
fn a_recording_is_transcribed_and_its_file_removed() {
    let wav = wav_file("done");
    let mut rec = recorder(Ok(Some(wav.clone())));
    let mut tr = adapter(Ok(transcript(false)));
    let state = step(&PttState::Recording, PttEvent::Released, &mut rec, &mut tr);
    assert_eq!(
        state,
        PttState::Done {
            text: "the answer".to_owned(),
            model: SpeechModel::Parakeet,
            fallback: false,
        }
    );
    assert_eq!(tr.calls, 1);
    assert!(!wav.exists());
}

#[test]
fn a_fallback_run_reports_the_model_that_ran() {
    let mut rec = recorder(Ok(Some(wav_file("fallback"))));
    let mut tr = adapter(Ok(transcript(true)));
    let state = step(&PttState::Recording, PttEvent::Released, &mut rec, &mut tr);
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
fn a_failed_transcription_shows_the_adapter_message() {
    let mut rec = recorder(Ok(Some(wav_file("failed"))));
    let mut tr = adapter(Err(fault_of(&SttError::ModelMissing)));
    let state = step(&PttState::Recording, PttEvent::Released, &mut rec, &mut tr);
    assert_eq!(
        state,
        PttState::Failed("no speech-to-text model is installed".to_owned())
    );
}

#[test]
fn a_recorder_failure_on_stop_is_failed_and_transcribes_nothing() {
    let mut rec = recorder(Err("the recording could not be saved".to_owned()));
    let mut tr = adapter(Ok(transcript(false)));
    let state = step(&PttState::Recording, PttEvent::Released, &mut rec, &mut tr);
    assert_eq!(
        state,
        PttState::Failed("the recording could not be saved".to_owned())
    );
    assert_eq!(tr.calls, 0);
}

#[test]
fn a_full_hold_and_release_ends_with_the_transcript_in_done() {
    let mut rec = recorder(Ok(Some(wav_file("full"))));
    let mut tr = adapter(Ok(transcript(false)));
    let state = step(&PttState::Idle, PttEvent::Pressed, &mut rec, &mut tr);
    assert_eq!(state, PttState::Recording);
    let state = step(&state, PttEvent::Released, &mut rec, &mut tr);
    assert_eq!(
        state,
        PttState::Done {
            text: "the answer".to_owned(),
            model: CHOSEN,
            fallback: false,
        }
    );
}
