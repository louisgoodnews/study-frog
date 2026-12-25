//! Part 7 of the `ui-settings` entries of the key registry (EPIC-087). Generated from `locales/en`.

use crate::registry::{KeyEntry, entry};

/// Slice 7 of `ui-settings` registry entries.
pub(super) const ENTRIES: &[KeyEntry] = &[
    entry("ui-settings-files-copy", "Copy", "ui-settings"),
    entry(
        "ui-settings-files-copy-hint",
        "Copy the path",
        "ui-settings",
    ),
    entry("ui-settings-reading-title", "Reading speed", "ui-settings"),
    entry(
        "ui-settings-reading-source-measured",
        "measured",
        "ui-settings",
    ),
    entry(
        "ui-settings-reading-source-default",
        "default, not measured",
        "ui-settings",
    ),
    entry(
        "ui-settings-reading-wpm-summary",
        "{ $wpm } words per minute ({ $source })",
        "ui-settings",
    ),
    entry(
        "ui-settings-reading-note",
        "Rehearsal compares how long you read an answer with this speed to suggest easier or harder ratings.",
        "ui-settings",
    ),
    entry(
        "ui-settings-reading-prompt",
        "Read at your normal pace, then press the button.",
        "ui-settings",
    ),
    entry(
        "ui-settings-reading-finish",
        "I have finished reading",
        "ui-settings",
    ),
    entry(
        "ui-settings-reading-finish-hint",
        "Marks this text as read.",
        "ui-settings",
    ),
    entry(
        "ui-settings-reading-result",
        "You read { $wpm } words per minute.",
        "ui-settings",
    ),
    entry("ui-settings-reading-use", "Use this speed", "ui-settings"),
    entry(
        "ui-settings-reading-use-hint",
        "Keeps the speed you measured.",
        "ui-settings",
    ),
    entry("ui-settings-reading-discard", "Discard", "ui-settings"),
    entry(
        "ui-settings-reading-discard-hint",
        "Throws away this reading test without saving it.",
        "ui-settings",
    ),
    entry(
        "ui-settings-reading-invalid",
        "That was too fast or too slow to be a reading test. Please try again.",
        "ui-settings",
    ),
    entry("ui-settings-reading-retry", "Try again", "ui-settings"),
    entry(
        "ui-settings-reading-retry-hint",
        "Runs the check again.",
        "ui-settings",
    ),
    entry(
        "ui-settings-reading-measure",
        "Measure my reading speed",
        "ui-settings",
    ),
    entry(
        "ui-settings-reading-measure-hint",
        "Measures how fast you read, to set the timing.",
        "ui-settings",
    ),
    entry(
        "ui-settings-reading-reset",
        "Use the default speed",
        "ui-settings",
    ),
    entry(
        "ui-settings-reading-reset-hint",
        "Uses the usual reading speed instead.",
        "ui-settings",
    ),
    entry(
        "ui-settings-fsrs-title",
        "FSRS parameter optimization",
        "ui-settings",
    ),
    entry(
        "ui-settings-fsrs-intro",
        "Fit personal FSRS-6 weights to your historical review logs to improve recall accuracy.",
        "ui-settings",
    ),
    entry(
        "ui-settings-fsrs-optimize",
        "Optimize FSRS Parameters",
        "ui-settings",
    ),
    entry(
        "ui-settings-fsrs-optimize-hint",
        "Fits the scheduling parameters to your reviews.",
        "ui-settings",
    ),
    entry(
        "ui-settings-fsrs-initial-loss",
        "Initial loss",
        "ui-settings",
    ),
    entry("ui-settings-fsrs-final-loss", "Final loss", "ui-settings"),
    entry("ui-settings-fsrs-improvement", "Improvement", "ui-settings"),
];
