//! Why a push-to-talk recording did not produce a file. Each case is a value the caller shows; nothing panics.

use std::fmt;
use std::io;

/// Why a recording failed.
#[derive(Debug)]
#[non_exhaustive]
pub enum RecordError {
    /// The system reports no default microphone.
    NoInputDevice,
    /// The microphone could not be configured or started. Holds the operating system's message. A denied
    /// microphone permission is reported here too, because the audio backend does not separate it.
    Device(String),
    /// The recording was made but the WAV file could not be written.
    Write(io::Error),
}

impl fmt::Display for RecordError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RecordError::NoInputDevice => write!(f, "no microphone is available"),
            RecordError::Device(message) => {
                write!(f, "the microphone could not be opened: {message}")
            }
            RecordError::Write(e) => write!(f, "the recording could not be saved: {e}"),
        }
    }
}
