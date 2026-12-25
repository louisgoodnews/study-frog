//! A recording failure in the form the UI shows (EPIC-083): a catalogue key and its named arguments, with the
//! English text kept for logs and for when no catalogue is built. Plain data, so the worker thread can send it.

use crate::record_error::RecordError;

/// A recording failure as the UI shows it: the catalogue key, the arguments its message takes, and the English text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordFault {
    /// The catalogue key of the message, for example `speech-mic-device`.
    pub key: &'static str,
    /// The named arguments of the message, as `(name, value)` pairs.
    pub args: Vec<(&'static str, String)>,
    /// The English text of the failure. Kept for logs and when no catalogue is built.
    pub english: String,
}

/// Failures raised by the microphone capture slot (`ptt_mic`) rather than the audio backend.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MicFailure {
    /// The folder for the temporary WAV file could not be created.
    Dir(String),
    /// The recorder slot mutex could not be locked.
    Unavailable,
    /// Stop was called when no recording had been started.
    NotStarted,
    /// The worker thread ended before sending an outcome.
    Stopped,
}

/// The fault for one `RecordError`: which catalogue message the UI shows, with which arguments.
pub fn record_fault(e: &RecordError) -> RecordFault {
    let (key, args) = record_key_and_args(e);
    RecordFault {
        key,
        args,
        english: e.to_string(),
    }
}

/// The fault for one `MicFailure`: which catalogue message the UI shows, with which arguments.
pub fn mic_fault(failure: &MicFailure) -> RecordFault {
    match failure {
        MicFailure::Dir(reason) => RecordFault {
            key: "speech-mic-dir-failed",
            args: vec![("reason", reason.clone())],
            english: format!("the recording folder could not be made: {reason}"),
        },
        MicFailure::Unavailable => RecordFault {
            key: "speech-mic-unavailable",
            args: Vec::new(),
            english: "the recorder is unavailable".to_owned(),
        },
        MicFailure::NotStarted => RecordFault {
            key: "speech-mic-not-started",
            args: Vec::new(),
            english: "no recording was started".to_owned(),
        },
        MicFailure::Stopped => RecordFault {
            key: "speech-mic-stopped",
            args: Vec::new(),
            english: "the recording stopped unexpectedly".to_owned(),
        },
    }
}

/// Recovers the `RecordFault` from an English error string emitted by `MicRecorder`, if it matches one of the
/// eight microphone/recorder failure shapes.
pub fn fault_from_message(message: &str) -> Option<RecordFault> {
    if let Some(reason) = message.strip_prefix("the recording folder could not be made: ") {
        return Some(mic_fault(&MicFailure::Dir(reason.to_owned())));
    }
    if message == "the recorder is unavailable" {
        return Some(mic_fault(&MicFailure::Unavailable));
    }
    if message == "no recording was started" {
        return Some(mic_fault(&MicFailure::NotStarted));
    }
    if message == "the recording stopped unexpectedly" {
        return Some(mic_fault(&MicFailure::Stopped));
    }
    if message == "no microphone is available" {
        return Some(record_fault(&RecordError::NoInputDevice));
    }
    if let Some(format) =
        message.strip_prefix("the microphone could not be opened: unsupported sample format ")
    {
        return Some(RecordFault {
            key: "speech-mic-format",
            args: vec![("format", format.to_owned())],
            english: message.to_owned(),
        });
    }
    if let Some(reason) = message.strip_prefix("the microphone could not be opened: ") {
        return Some(record_fault(&RecordError::Device(reason.to_owned())));
    }
    if let Some(reason) = message.strip_prefix("the recording could not be saved: ") {
        return Some(RecordFault {
            key: "speech-mic-save",
            args: vec![("reason", reason.to_owned())],
            english: message.to_owned(),
        });
    }
    None
}

/// The catalogue key and arguments for a `RecordError`.
fn record_key_and_args(e: &RecordError) -> (&'static str, Vec<(&'static str, String)>) {
    match e {
        RecordError::NoInputDevice => ("speech-mic-device", Vec::new()),
        RecordError::Device(message) => {
            if let Some(format) = message.strip_prefix("unsupported sample format ") {
                ("speech-mic-format", vec![("format", format.to_owned())])
            } else {
                ("speech-mic-stream", vec![("reason", message.clone())])
            }
        }
        RecordError::Write(err) => ("speech-mic-save", vec![("reason", err.to_string())]),
    }
}
