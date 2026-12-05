//! Why a transcription failed. Each case is a value the caller shows; a missing model is never a panic.

use std::fmt;
use std::io;

/// Why a transcription did not produce text.
#[derive(Debug)]
pub enum SttError {
    /// Neither the chosen model nor the fallback has its files. The caller shows the no-model state.
    ModelMissing,
    /// The recording is not there, so there is nothing to transcribe. Holds the path that was asked for.
    AudioMissing(String),
    /// The recognizer could not be started, for example because the runtime binary is not at its path.
    Start(io::Error),
    /// The recognizer exited with an error. Holds the tail of its standard error.
    Runtime(String),
    /// The recognizer finished but printed no transcript.
    NoTranscript,
}

impl fmt::Display for SttError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SttError::ModelMissing => write!(f, "no speech-to-text model is installed"),
            SttError::AudioMissing(path) => write!(f, "the recording is missing: {path}"),
            SttError::Start(e) => write!(f, "the speech runtime could not start: {e}"),
            SttError::Runtime(tail) => write!(f, "the speech runtime failed: {tail}"),
            SttError::NoTranscript => write!(f, "the speech runtime printed no transcript"),
        }
    }
}
