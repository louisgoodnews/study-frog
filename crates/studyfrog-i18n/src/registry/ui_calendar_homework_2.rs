//! The `ui-calendar` homework, marks, and session entries of the key registry, part 2 (EPIC-087).

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-calendar` homework, marks, and session areas, part 2.
pub const ENTRIES: &[KeyEntry] = &[
    entry(
        "calendar-homework-form-edit-heading",
        "Edit homework",
        "calendar",
    ),
    entry(
        "calendar-homework-form-new-heading",
        "New homework",
        "calendar",
    ),
    entry("calendar-homework-form-title", "Title", "calendar"),
    entry("calendar-homework-form-course", "Course", "calendar"),
    entry("calendar-homework-form-no-course", "No course", "calendar"),
    entry("calendar-homework-form-due", "Due", "calendar"),
    entry("calendar-homework-form-date-hint", "YYYY-MM-DD", "calendar"),
    entry("calendar-homework-form-time-hint", "HH:MM", "calendar"),
    entry("calendar-homework-form-estimate", "Estimate", "calendar"),
    entry("calendar-homework-form-min-unit", "min", "calendar"),
    entry("calendar-homework-form-priority", "Priority", "calendar"),
    entry("calendar-homework-tab-all", "All", "calendar"),
    entry("calendar-homework-tab-active", "Active", "calendar"),
    entry("calendar-homework-tab-due-today", "Due today", "calendar"),
    entry("calendar-homework-tab-overdue", "Overdue", "calendar"),
    entry("calendar-homework-tab-completed", "Completed", "calendar"),
    entry(
        "calendar-homework-summary-one",
        "{ $tab }: 1 item",
        "calendar",
    ),
    entry(
        "calendar-homework-summary-other",
        "{ $tab }: { $count } items",
        "calendar",
    ),
    entry("calendar-homework-heading", "Homework", "calendar"),
    entry(
        "calendar-homework-tab-hint",
        "Shows the homework with this status.",
        "calendar",
    ),
    entry("calendar-homework-new", "+ New homework", "calendar"),
    entry(
        "calendar-homework-new-hint",
        "Starts a new homework item.",
        "calendar",
    ),
    entry("calendar-urgency-overdue", "Overdue", "calendar"),
    entry("calendar-urgency-due-today", "Due today", "calendar"),
    entry("calendar-urgency-upcoming", "Due soon", "calendar"),
    entry("calendar-urgency-later", "Later", "calendar"),
    entry("calendar-urgency-completed", "Done", "calendar"),
    entry(
        "calendar-marks-item-line",
        "{ $title } · due { $time } · { $urgency }",
        "calendar",
    ),
    entry("calendar-marks-homework-due", "Homework due:", "calendar"),
    entry("calendar-session-remind-me", "Remind me", "calendar"),
    entry("calendar-session-stack", "Stack", "calendar"),
    entry("calendar-session-edit-heading", "Edit entry", "calendar"),
    entry("calendar-session-new-heading", "New entry", "calendar"),
    entry("calendar-session-date", "Date (YYYY-MM-DD)", "calendar"),
    entry("calendar-session-time", "Time (HH:MM)", "calendar"),
    entry(
        "calendar-session-duration",
        "Duration (minutes)",
        "calendar",
    ),
    entry("calendar-session-save", "Save entry", "calendar"),
    entry(
        "calendar-session-save-hint",
        "Saves this diary entry.",
        "calendar",
    ),
];
