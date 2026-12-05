//! What a finished push-to-talk recording produced: a saved WAV file, or nothing because it was too short.

use std::path::PathBuf;

use crate::record_error::RecordError;

/// A recording that ended normally.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum RecordOutcome {
    /// The WAV file was written. Holds its path and its length in samples at 16 kHz.
    Saved {
        /// Where the 16 kHz mono WAV file was written.
        path: PathBuf,
        /// Number of samples in the file.
        samples: usize,
    },
    /// The recording was shorter than 0.2 seconds, so no file was written. Holds the samples it had.
    TooShort {
        /// Number of samples captured before the release.
        samples: usize,
    },
}

/// The result of one recording: an outcome, or the error that stopped it.
pub type RecordResult = Result<RecordOutcome, RecordError>;
