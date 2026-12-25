//! Indirect and plural UI registry entries, part 2 (EPIC-087).

use super::KeyEntry;
use crate::registry::entry;

/// Registry entries of indirect and plural UI strings, part 2.
pub const ENTRIES: &[KeyEntry] = &[
    entry("calendar-reminder-in-min", "in { $min } min", "ui-calendar"),
    entry(
        "calendar-reminder-in-hours",
        "in { $hours } h",
        "ui-calendar",
    ),
    entry("calendar-reminder-in-days", "{ $n ->", "ui-calendar"),
    entry(
        "calendar-reminder-line",
        "{ $title } ({ $lead }, { $date } { $time })",
        "ui-calendar",
    ),
    entry(
        "calendar-reminder-homework-line",
        "{ $title } (due in { $left }, { $date } { $time })",
        "ui-calendar",
    ),
    entry(
        "calendar-reminder-check-failed",
        "Checking reminders failed: { $error }",
        "ui-calendar",
    ),
    entry("calendar-reminder-title", "Reminder", "ui-calendar"),
    entry(
        "calendar-reminder-notify",
        "Reminder: { $detail }",
        "ui-calendar",
    ),
    entry(
        "calendar-reminder-homework-title",
        "Homework due",
        "ui-calendar",
    ),
    entry(
        "calendar-reminder-homework-notify",
        "Homework: { $detail }",
        "ui-calendar",
    ),
    entry(
        "calendar-reviews-bad-date",
        "Type the date as 2026-11-20.",
        "ui-calendar",
    ),
    entry("calendar-reviews-moved", "{ $n ->", "ui-calendar"),
    entry(
        "calendar-reviews-moved-warn",
        "{ $base } { $warning }",
        "ui-calendar",
    ),
    entry(
        "calendar-reviews-move-failed",
        "Could not move the reviews: { $error }",
        "ui-calendar",
    ),
    entry("diary-scale-level", "Level { $level }", "ui-diary"),
    entry(
        "diary-scale-level-tooltip",
        "{ $level } – { $label }: { $desc }",
        "ui-diary",
    ),
    entry("ui-editor-choice-type-open", "Open text", "ui-editor"),
    entry("ui-editor-choice-type-single", "Single choice", "ui-editor"),
    entry(
        "ui-editor-choice-type-multiple",
        "Multiple select",
        "ui-editor",
    ),
    entry(
        "ui-editor-choice-refuse-open",
        "Open text has no options. Choose the answer type first.",
        "ui-editor",
    ),
];
