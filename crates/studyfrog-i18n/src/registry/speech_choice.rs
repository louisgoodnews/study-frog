//! The `speech` entries for the speech-to-text model chooser and status lines (EPIC-083).
//! Their English text lives in `locales/en/common.ftl`.

use super::{KeyEntry, entry};

/// Registry entries of the speech model chooser and its Parakeet/Whisper descriptions.
pub const SPEECH_CHOICE: &[KeyEntry] = &[
    entry(
        "speech-no-model",
        "No speech model is downloaded yet. Download one in the setup, then it is used here.",
        "speech",
    ),
    entry("speech-in-use", "Using { $model }.", "speech"),
    entry(
        "speech-in-use-fallback",
        "Using { $model }. The model you chose could not load, so the fallback is in use.",
        "speech",
    ),
    entry("speech-chooser-heading", "Speech-to-text model", "speech"),
    entry(
        "speech-chooser-subtitle",
        "Choose the model that suits your computer and connection. Choosing downloads nothing.",
        "speech",
    ),
    entry(
        "speech-chooser-open-setup",
        "Open setup for speech downloads…",
        "speech",
    ),
    entry(
        "speech-chooser-open-setup-hint",
        "Opens the setup wizard to download speech models.",
        "speech",
    ),
    entry(
        "speech-chooser-answer-time",
        "Answer time for 10 seconds of speech: { $value }",
        "speech",
    ),
    entry("speech-chooser-download", "Download: { $value }", "speech"),
    entry("speech-chooser-accuracy", "Accuracy: { $value }", "speech"),
    entry("speech-chooser-memory", "Memory: { $value }", "speech"),
    entry("speech-chooser-licence", "Licence: { $value }", "speech"),
    entry("speech-choice-parakeet-name", "Parakeet TDT v3", "speech"),
    entry(
        "speech-choice-parakeet-title",
        "Parakeet TDT v3 (recommended)",
        "speech",
    ),
    entry(
        "speech-choice-parakeet-answer-time",
        "About 1 to 2 seconds",
        "speech",
    ),
    entry("speech-choice-parakeet-download", "About 671 MB", "speech"),
    entry(
        "speech-choice-parakeet-accuracy",
        "Equal to Whisper within this sample (German 4 errors, English 8 errors in about 6 clips). The sample is too small to tell them apart.",
        "speech",
    ),
    entry(
        "speech-choice-parakeet-memory",
        "Not yet measured on Windows",
        "speech",
    ),
    entry(
        "speech-choice-parakeet-licence",
        "Attribution to NVIDIA is shown in the app (CC-BY-4.0)",
        "speech",
    ),
    entry("speech-choice-whisper-name", "Whisper small", "speech"),
    entry(
        "speech-choice-whisper-title",
        "Whisper small (alternative)",
        "speech",
    ),
    entry(
        "speech-choice-whisper-answer-time",
        "About 5 seconds",
        "speech",
    ),
    entry("speech-choice-whisper-download", "About 375 MB", "speech"),
    entry(
        "speech-choice-whisper-accuracy",
        "Equal to Parakeet within this sample (German 3 errors, English 9 errors in about 6 clips). The sample is too small to tell them apart.",
        "speech",
    ),
    entry(
        "speech-choice-whisper-memory",
        "About 0.96 GB on Windows, measured another way, so not comparable with Parakeet",
        "speech",
    ),
    entry(
        "speech-choice-whisper-licence",
        "MIT code; the attribution notice is shown in the app",
        "speech",
    ),
];
