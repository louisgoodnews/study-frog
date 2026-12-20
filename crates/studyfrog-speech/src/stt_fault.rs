//! A transcription failure in the form the UI shows (STORY-0322): a catalogue key and its named arguments, with the
//! English text kept for logs and for when no catalogue is built. It is plain data, so the worker thread can send it.

use std::io;

use crate::runtime_failure::is_missing_dll;
use crate::stt_error::SttError;

/// A transcription failure as the UI shows it: the catalogue key, the arguments its message takes, and the English text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SttFault {
    /// The catalogue key of the message, for example `speech-stt-no-model`.
    pub key: &'static str,
    /// The named arguments of the message, as `(name, value)` pairs.
    pub args: Vec<(&'static str, String)>,
    /// The English text of the failure. Shown only when no catalogue is built.
    pub english: String,
}

/// The fault for one transcription error: which message the UI shows, with which arguments.
pub fn fault_of(e: &SttError) -> SttFault {
    let (key, args) = key_and_args(e);
    SttFault {
        key,
        args,
        english: e.to_string(),
    }
}

/// The catalogue key of a failure and the arguments its message takes.
fn key_and_args(e: &SttError) -> (&'static str, Vec<(&'static str, String)>) {
    match e {
        SttError::ModelMissing => ("speech-stt-no-model", Vec::new()),
        SttError::AudioMissing(path) => ("speech-stt-audio-missing", vec![("path", path.clone())]),
        SttError::Start(err) => start_key(err),
        SttError::Runtime {
            code: Some(code),
            line: Some(line),
        } => (
            "speech-stt-exit-code",
            vec![("code", code.to_string()), ("line", line.clone())],
        ),
        SttError::Runtime {
            code: Some(code),
            line: None,
        } => (
            "speech-stt-exit-code-quiet",
            vec![("code", code.to_string())],
        ),
        SttError::Runtime {
            code: None,
            line: Some(line),
        } => ("speech-stt-signal", vec![("line", line.clone())]),
        SttError::Runtime {
            code: None,
            line: None,
        } => ("speech-stt-signal-quiet", Vec::new()),
        SttError::NoTranscript => ("speech-stt-no-transcript", Vec::new()),
    }
}

/// The key for a program that would not start: a missing DLL, a missing program, or another refusal by the OS.
fn start_key(err: &io::Error) -> (&'static str, Vec<(&'static str, String)>) {
    let reason = vec![("reason", err.to_string())];
    if is_missing_dll(err, cfg!(windows)) {
        return ("speech-stt-start-dll", reason);
    }
    if err.kind() == io::ErrorKind::NotFound {
        return ("speech-stt-start-not-found", reason);
    }
    ("speech-stt-start-failed", reason)
}
