//! The `speech` entries of the key registry: the messages of a failed speech-to-text transcription (STORY-0322).

use super::{KeyEntry, entry};

/// Registry entries of the speech-to-text failures, which live in the `common` file.
pub const SPEECH: &[KeyEntry] = &[
    entry(
        "speech-stt-no-model",
        "No speech-to-text model is installed.",
        "speech",
    ),
    entry(
        "speech-stt-audio-missing",
        "The recording is missing: { $path }",
        "speech",
    ),
    entry(
        "speech-stt-start-dll",
        "A DLL the speech runtime needs was not found, so it cannot load. Its folder may not be on PATH, or the runtime is incomplete ({ $reason }).",
        "speech",
    ),
    entry(
        "speech-stt-start-not-found",
        "The speech runtime program was not found: { $reason }",
        "speech",
    ),
    entry(
        "speech-stt-start-failed",
        "The speech runtime could not start: { $reason }",
        "speech",
    ),
    entry(
        "speech-stt-exit-code",
        "The speech runtime failed (exit code { $code }): { $line }",
        "speech",
    ),
    entry(
        "speech-stt-exit-code-quiet",
        "The speech runtime failed (exit code { $code }) and printed no error text.",
        "speech",
    ),
    entry(
        "speech-stt-signal",
        "The speech runtime failed (no exit code, it was ended by a signal): { $line }",
        "speech",
    ),
    entry(
        "speech-stt-signal-quiet",
        "The speech runtime failed (no exit code, it was ended by a signal) and printed no error text.",
        "speech",
    ),
    entry(
        "speech-stt-no-transcript",
        "The speech runtime printed no transcript.",
        "speech",
    ),
];
