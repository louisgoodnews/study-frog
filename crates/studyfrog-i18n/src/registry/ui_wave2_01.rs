//! Wave 2 key registry entries, part 1: read-aloud, picture error, and classroom tip.

use super::KeyEntry;
use crate::registry::entry;

/// Wave 2 registry entries, part 1.
pub const ENTRIES: &[KeyEntry] = &[
    entry(
        "picture-add-failed",
        "Could not add the picture: { $error }",
        "picture",
    ),
    entry(
        "speech-read-english-only",
        "Read aloud is English only for now",
        "speech",
    ),
    entry(
        "speech-read-no-voice",
        "Read aloud needs the English voice, which is not installed. Install it in the setup wizard's speech section.",
        "speech",
    ),
    entry(
        "speech-read-bad-text",
        "There is no English text to read.",
        "speech",
    ),
    entry(
        "speech-read-failed",
        "Read aloud failed: { $reason }",
        "speech",
    ),
    entry(
        "speech-read-wav-unreadable",
        "Read aloud failed: the runtime wrote an unreadable file.",
        "speech",
    ),
    entry(
        "speech-read-no-audio-error",
        "No audio output is available ({ $error }).",
        "speech",
    ),
    entry(
        "speech-read-no-audio",
        "No audio output is available.",
        "speech",
    ),
    entry(
        "speech-read-no-folders",
        "The application folders are not known.",
        "speech",
    ),
    entry("speech-read-models-folder", "the models folder", "speech"),
    entry(
        "ui-tips-explain-classroom",
        "A simulated lecture with a teacher and study partners.",
        "ui-diary",
    ),
];
