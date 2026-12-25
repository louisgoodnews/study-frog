//! The fault the UI shows for each recording and microphone error (EPIC-083): the catalogue key, its arguments,
//! and the English text. No audio device is opened; the errors are built directly.

use std::io;

use studyfrog_speech::record_error::RecordError;
use studyfrog_speech::record_fault::{MicFailure, fault_from_message, mic_fault, record_fault};

#[test]
fn no_input_device_maps_to_speech_mic_device() {
    let fault = record_fault(&RecordError::NoInputDevice);
    assert_eq!(fault.key, "speech-mic-device");
    assert!(fault.args.is_empty());
    assert_eq!(fault.english, "no microphone is available");
    assert_eq!(fault_from_message(&fault.english), Some(fault));
}

#[test]
fn unsupported_sample_format_maps_to_speech_mic_format() {
    let err = RecordError::Device("unsupported sample format F64".to_owned());
    let fault = record_fault(&err);
    assert_eq!(fault.key, "speech-mic-format");
    assert_eq!(fault.args, vec![("format", "F64".to_owned())]);
    assert_eq!(
        fault.english,
        "the microphone could not be opened: unsupported sample format F64"
    );
    assert_eq!(fault_from_message(&fault.english), Some(fault));
}

#[test]
fn device_stream_error_maps_to_speech_mic_stream() {
    let err = RecordError::Device("access denied".to_owned());
    let fault = record_fault(&err);
    assert_eq!(fault.key, "speech-mic-stream");
    assert_eq!(fault.args, vec![("reason", "access denied".to_owned())]);
    assert_eq!(
        fault.english,
        "the microphone could not be opened: access denied"
    );
    assert_eq!(fault_from_message(&fault.english), Some(fault));
}

#[test]
fn write_error_maps_to_speech_mic_save() {
    let err = RecordError::Write(io::Error::new(io::ErrorKind::PermissionDenied, "disk full"));
    let fault = record_fault(&err);
    assert_eq!(fault.key, "speech-mic-save");
    assert_eq!(fault.args.len(), 1);
    assert_eq!(fault.args[0].0, "reason");
    assert!(fault.args[0].1.contains("disk full"));
    assert!(
        fault
            .english
            .starts_with("the recording could not be saved: ")
    );
    assert_eq!(fault_from_message(&fault.english), Some(fault));
}

#[test]
fn mic_dir_failure_maps_to_speech_mic_dir_failed() {
    let fault = mic_fault(&MicFailure::Dir("read-only".to_owned()));
    assert_eq!(fault.key, "speech-mic-dir-failed");
    assert_eq!(fault.args, vec![("reason", "read-only".to_owned())]);
    assert_eq!(
        fault.english,
        "the recording folder could not be made: read-only"
    );
    assert_eq!(fault_from_message(&fault.english), Some(fault));
}

#[test]
fn mic_slot_failures_map_to_their_keys_and_round_trip() {
    let cases = [
        (
            MicFailure::Unavailable,
            "speech-mic-unavailable",
            "the recorder is unavailable",
        ),
        (
            MicFailure::NotStarted,
            "speech-mic-not-started",
            "no recording was started",
        ),
        (
            MicFailure::Stopped,
            "speech-mic-stopped",
            "the recording stopped unexpectedly",
        ),
    ];
    for (failure, key, english) in cases {
        let fault = mic_fault(&failure);
        assert_eq!(fault.key, key);
        assert!(fault.args.is_empty());
        assert_eq!(fault.english, english);
        assert_eq!(fault_from_message(&fault.english), Some(fault));
    }
    assert_eq!(fault_from_message("unrelated error"), None);
}
