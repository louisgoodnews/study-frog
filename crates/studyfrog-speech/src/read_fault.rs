//! A read-aloud notice or failure in the form the UI shows (EPIC-083): a catalogue key and its named arguments, with
//! the English text kept for logs and for when no catalogue is built. Plain data, so the worker thread can send it.

use crate::read_language::MESSAGE_ENGLISH_ONLY;
use crate::read_state::NO_VOICE_MESSAGE;
use crate::runner::SpeechError;

/// A read-aloud notice or failure as the UI shows it: the catalogue key, its arguments, and the English text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadFault {
    /// The catalogue key of the message, for example `speech-read-failed`.
    pub key: &'static str,
    /// The named arguments of the message, as `(name, value)` pairs.
    pub args: Vec<(&'static str, String)>,
    /// The English text of the message. Kept for logs and when no catalogue is built.
    pub english: String,
}

/// The fault for one `SpeechError`: which catalogue message the UI shows, with which arguments.
pub fn fault_of(err: &SpeechError) -> ReadFault {
    match err {
        SpeechError::ModelMissing(_) => no_voice_fault(),
        SpeechError::BadText => ReadFault {
            key: "speech-read-bad-text",
            args: Vec::new(),
            english: "There is no English text to read.".to_owned(),
        },
        SpeechError::Runtime(reason) => ReadFault {
            key: "speech-read-failed",
            args: vec![("reason", reason.clone())],
            english: format!("Read aloud failed: {reason}"),
        },
        SpeechError::Wav(_) => ReadFault {
            key: "speech-read-wav-unreadable",
            args: Vec::new(),
            english: "Read aloud failed: the runtime wrote an unreadable file.".to_owned(),
        },
        SpeechError::Io(err) => ReadFault {
            key: "speech-read-failed",
            args: vec![("reason", err.to_string())],
            english: format!("Read aloud failed: {err}"),
        },
    }
}

/// The fault shown when the English voice is not installed.
pub fn no_voice_fault() -> ReadFault {
    ReadFault {
        key: "speech-read-no-voice",
        args: Vec::new(),
        english: NO_VOICE_MESSAGE.to_owned(),
    }
}

/// The fault shown when the card's language is not English (or is unset).
pub fn english_only_fault() -> ReadFault {
    ReadFault {
        key: "speech-read-english-only",
        args: Vec::new(),
        english: MESSAGE_ENGLISH_ONLY.to_owned(),
    }
}

/// The fault shown when the application folders are not known on the worker thread.
pub fn no_folders_fault() -> ReadFault {
    ReadFault {
        key: "speech-read-no-folders",
        args: Vec::new(),
        english: "The application folders are not known.".to_owned(),
    }
}
