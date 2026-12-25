//! Wave 4 UI entries of the key registry (EPIC-087 final key allocation).

use crate::registry::KeyEntry;
use crate::registry::entry;

/// Registry entries of Wave 4 strings.
pub const ENTRIES: &[KeyEntry] = &[
    entry(
        "calendar-session-must-be-whole-number",
        "{ $what } must be a whole number",
        "ui-calendar",
    ),
    entry(
        "calendar-session-field-repeat-interval",
        "Repeat interval",
        "ui-calendar",
    ),
    entry(
        "calendar-session-bad-end-date",
        "The end date must look like 2026-12-31",
        "ui-calendar",
    ),
    entry(
        "calendar-session-field-occurrences",
        "The number of occurrences",
        "ui-calendar",
    ),
    entry(
        "calendar-session-bad-date",
        "The date must look like 2026-12-31",
        "ui-calendar",
    ),
    entry(
        "calendar-session-bad-time",
        "The time must look like 09:30",
        "ui-calendar",
    ),
    entry(
        "calendar-session-field-duration",
        "The duration",
        "ui-calendar",
    ),
    entry(
        "ui-misc-console-script-started",
        "started { $job }; its output follows when it ends",
        "ui-misc",
    ),
    entry(
        "games-case-only-local-checks",
        "Only a local model checks the justification, so the keyword check is shown.",
        "ui-games",
    ),
    entry(
        "games-case-no-json",
        "the reply had no JSON object",
        "ui-games",
    ),
    entry(
        "games-case-local-check-failed",
        "The local model could not check it ({ $error }); the keyword check is shown.",
        "ui-games",
    ),
    entry(
        "ui-exec-engine-not-saved",
        "{ $engine } (not saved: { $error })",
        "ui-exec",
    ),
];
