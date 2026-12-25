//! The `speech` entries for push-to-talk, microphone errors, and spoken/typed answers (EPIC-083).
//! Their English text lives in `locales/en/common.ftl`.

use super::{KeyEntry, entry};

/// Registry entries of push-to-talk, microphone faults, and answer controls.
pub const SPEECH_PTT: &[KeyEntry] = &[
    entry(
        "speech-mic-dir-failed",
        "the recording folder could not be made: { $reason }",
        "speech",
    ),
    entry(
        "speech-mic-unavailable",
        "the recorder is unavailable",
        "speech",
    ),
    entry(
        "speech-mic-not-started",
        "no recording was started",
        "speech",
    ),
    entry(
        "speech-mic-stopped",
        "the recording stopped unexpectedly",
        "speech",
    ),
    entry("speech-mic-device", "no microphone is available", "speech"),
    entry(
        "speech-mic-format",
        "the microphone could not be opened: unsupported sample format { $format }",
        "speech",
    ),
    entry(
        "speech-mic-stream",
        "the microphone could not be opened: { $reason }",
        "speech",
    ),
    entry(
        "speech-mic-save",
        "the recording could not be saved: { $reason }",
        "speech",
    ),
    entry(
        "speech-ptt-no-folders",
        "the application folders are not known",
        "speech",
    ),
    entry("speech-ptt-hold-button", "Hold to speak", "speech"),
    entry(
        "speech-ptt-hold-hint",
        "Hold the button and speak your answer; release it to transcribe.",
        "speech",
    ),
    entry(
        "speech-ptt-recording",
        "Recording. Release the button to transcribe.",
        "speech",
    ),
    entry(
        "speech-ptt-transcribing",
        "Transcribing your answer.",
        "speech",
    ),
    entry(
        "speech-ptt-transcribed",
        "Transcribed. { $status }",
        "speech",
    ),
    entry(
        "speech-ptt-too-short",
        "The recording was too short, so nothing was transcribed.",
        "speech",
    ),
    entry("speech-ptt-failed", "Speech failed: { $message }", "speech"),
    entry("speech-answer-label", "Your answer", "speech"),
    entry("speech-answer-placeholder", "type your answer", "speech"),
    entry("speech-answer-submit", "Submit answer", "speech"),
    entry(
        "speech-answer-submit-hint",
        "Checks your typed answer.",
        "speech",
    ),
];
