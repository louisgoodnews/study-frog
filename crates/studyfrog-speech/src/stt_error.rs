//! Why a transcription failed. Each case is a value the caller shows; a missing model is never a panic.

use std::fmt;
use std::io;

use crate::runtime_failure::start_reason;

/// Why a transcription did not produce text.
#[derive(Debug)]
pub enum SttError {
    /// Neither the chosen model nor the fallback has its files. The caller shows the no-model state.
    ModelMissing,
    /// The recording is not there, so there is nothing to transcribe. Holds the path that was asked for.
    AudioMissing(String),
    /// The recognizer could not be started: the program or a DLL it needs is missing, or the OS refused it.
    Start(io::Error),
    /// The recognizer exited with an error. Holds the reason: the exit code and the first line of its error output.
    Runtime(String),
    /// The recognizer finished but printed no transcript.
    NoTranscript,
}

impl fmt::Display for SttError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SttError::ModelMissing => write!(f, "no speech-to-text model is installed"),
            SttError::AudioMissing(path) => write!(f, "the recording is missing: {path}"),
            SttError::Start(e) => write!(f, "{}", start_reason(e, cfg!(windows))),
            SttError::Runtime(reason) => write!(f, "{reason}"),
            SttError::NoTranscript => write!(f, "the speech runtime printed no transcript"),
        }
    }
}
