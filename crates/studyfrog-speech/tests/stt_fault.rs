//! The fault the UI shows for each transcription error (STORY-0322): the catalogue key, its arguments, and the English
//! text, which is the error's `Display` text. No recognizer runs here; the errors are built directly.

use studyfrog_speech::stt_error::SttError;
use studyfrog_speech::stt_fault::fault_of;

#[test]
fn a_missing_model_maps_to_the_no_model_key_with_no_arguments() {
    let fault = fault_of(&SttError::ModelMissing);
    assert_eq!(fault.key, "speech-stt-no-model");
    assert!(fault.args.is_empty());
    assert_eq!(fault.english, "no speech-to-text model is installed");
}

#[test]
fn a_missing_recording_carries_its_path() {
    let fault = fault_of(&SttError::AudioMissing("cache/push.wav".to_owned()));
    assert_eq!(fault.key, "speech-stt-audio-missing");
    assert_eq!(fault.args, vec![("path", "cache/push.wav".to_owned())]);
    assert_eq!(fault.english, "the recording is missing: cache/push.wav");
}

#[test]
fn a_runtime_exit_with_a_line_carries_the_code_and_the_line() {
    let error = SttError::Runtime {
        code: Some(3),
        line: Some("bad model".to_owned()),
    };
    let fault = fault_of(&error);
    assert_eq!(fault.key, "speech-stt-exit-code");
    assert_eq!(
        fault.args,
        vec![("code", "3".to_owned()), ("line", "bad model".to_owned())]
    );
    assert_eq!(
        fault.english,
        "the speech runtime failed (exit code 3): bad model"
    );
}

#[test]
fn a_runtime_exit_without_output_uses_the_quiet_key() {
    let fault = fault_of(&SttError::Runtime {
        code: Some(1),
        line: None,
    });
    assert_eq!(fault.key, "speech-stt-exit-code-quiet");
    assert_eq!(fault.args, vec![("code", "1".to_owned())]);
    assert_eq!(
        fault.english,
        "the speech runtime failed (exit code 1) and printed no error text"
    );
}

#[test]
fn a_runtime_ended_by_a_signal_has_no_exit_code_argument() {
    let fault = fault_of(&SttError::Runtime {
        code: None,
        line: None,
    });
    assert_eq!(fault.key, "speech-stt-signal-quiet");
    assert!(fault.args.is_empty());
}

#[test]
fn a_missing_transcript_maps_to_its_key() {
    let fault = fault_of(&SttError::NoTranscript);
    assert_eq!(fault.key, "speech-stt-no-transcript");
    assert_eq!(fault.english, "the speech runtime printed no transcript");
}
