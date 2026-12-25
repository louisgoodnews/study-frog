//! Wave 5 UI entries of the key registry (EPIC-087 final polish).

use crate::registry::KeyEntry;
use crate::registry::entry;

/// Registry entries of Wave 5 strings.
pub const ENTRIES: &[KeyEntry] = &[
    entry(
        "calendar-reminder-lead-at-time",
        "At the time",
        "ui-calendar",
    ),
    entry(
        "calendar-reminder-lead-15m",
        "15 minutes before",
        "ui-calendar",
    ),
    entry("calendar-reminder-lead-1h", "1 hour before", "ui-calendar"),
    entry("calendar-reminder-lead-1d", "1 day before", "ui-calendar"),
    entry("calendar-reminder-lead-1w", "1 week before", "ui-calendar"),
    entry("calendar-homework-summary", "{ $n ->", "ui-calendar"),
    entry("ui-editor-learn-report-runs", "{ $n ->", "ui-editor"),
    entry("ui-editor-learn-report-items", "{ $n ->", "ui-editor"),
    entry(
        "ui-editor-learn-report-counts",
        "{ $runs } ({ $finished } finished), { $items } reached.",
        "ui-editor",
    ),
    entry("games-bio-recorded", "Bio event recorded.", "ui-games"),
    entry("games-bio-removed", "Bio event removed.", "ui-games"),
    entry(
        "games-phase2-no-initial",
        "No cards, questions, or notes available for Initial Learning in this scope.",
        "ui-games",
    ),
    entry(
        "games-phase2-need-survival",
        "Need at least 1 card or question in scope for Survival.",
        "ui-games",
    ),
    entry(
        "games-phase2-need-sequence",
        "Need at least 2 distinct items in scope for Sequence.",
        "ui-games",
    ),
    entry(
        "games-phase2-need-quiz",
        "Need at least 1 card or question in scope for Quiz Grid.",
        "ui-games",
    ),
    entry(
        "games-memory-need-stack",
        "Tick a stack in the What step, or open one in the library, then start the memory game.",
        "ui-games",
    ),
    entry(
        "ui-exec-chosen-in-settings",
        "chosen in the settings",
        "ui-exec",
    ),
    entry("ui-misc-jobs-access-read", "read", "ui-misc"),
    entry("ui-misc-jobs-access-write", "write", "ui-misc"),
    entry("ui-misc-jobs-access-destructive", "destructive", "ui-misc"),
    entry("ui-misc-canvas-badge-card", "CARD", "ui-misc"),
    entry("ui-misc-canvas-badge-note", "NOTE", "ui-misc"),
    entry("ui-misc-canvas-badge-text", "TEXT", "ui-misc"),
];
