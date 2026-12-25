//! Wave 2 key registry entries, part 6: library columns/bulk, stack view, calendar, reports, settings.

use super::KeyEntry;
use crate::registry::entry;

/// Wave 2 registry entries, part 6.
pub const ENTRIES: &[KeyEntry] = &[
    entry("library-col-created", "Created", "ui-folders"),
    entry("library-col-updated", "Updated", "ui-folders"),
    entry("library-col-path", "Path", "ui-folders"),
    entry("folders-default-note-title", "Untitled", "ui-folders"),
    entry("library-bulk-undone", "Undone.", "ui-folders"),
    entry(
        "library-bulk-undo-failed",
        "Could not undo: { $error }",
        "ui-folders",
    ),
    entry(
        "library-bulk-filter-save-failed",
        "Could not save the filter: { $error }",
        "ui-folders",
    ),
    entry(
        "library-bulk-filter-not-saved",
        "Not saved: { $error }.",
        "ui-folders",
    ),
    entry(
        "library-load-failed",
        "Could not read the library: { $error }",
        "ui-folders",
    ),
    entry("ui-items-goals-saved", "Goals saved.", "ui-items"),
    entry(
        "ui-items-goals-save-failed",
        "Could not save the goals: { $error }",
        "ui-items",
    ),
    entry(
        "ui-items-summary-load-failed",
        "Could not read the summary: { $error }",
        "ui-items",
    ),
    entry(
        "ui-items-goals-load-failed",
        "Could not read the goals: { $error }",
        "ui-items",
    ),
    entry(
        "ui-items-status-set-failed",
        "Could not set the status: { $error }",
        "ui-items",
    ),
    entry(
        "ui-items-format-set-failed",
        "Could not change the format comparison: { $error }",
        "ui-items",
    ),
    entry(
        "ui-items-stack-move-failed",
        "Could not move the stack: { $error }",
        "ui-items",
    ),
    entry(
        "ui-items-pres-set-failed",
        "Could not set the presentation: { $error }",
        "ui-items",
    ),
    entry(
        "calendar-homework-bad-due-date",
        "the due date must look like 2026-11-30",
        "ui-calendar",
    ),
    entry(
        "calendar-homework-bad-due-time",
        "the due time must look like 18:30",
        "ui-calendar",
    ),
    entry(
        "calendar-board-no-column",
        "No column named { $name }.",
        "ui-calendar",
    ),
    entry(
        "calendar-board-bad-estimate",
        "The estimate must be a whole number.",
        "ui-calendar",
    ),
    entry("calendar-reviews-undone", "Move undone.", "ui-calendar"),
    entry(
        "calendar-timetable-empty-title",
        "the course title cannot be empty",
        "ui-calendar",
    ),
    entry(
        "reports-exp-compute-failed",
        "Could not compute the performance: { $error }",
        "ui-reports",
    ),
    entry(
        "reports-drill-busy",
        "Finish or stop the current run first.",
        "ui-reports",
    ),
    entry(
        "reports-compute-failed",
        "Could not compute the reports: { $error }",
        "ui-reports",
    ),
    entry(
        "reports-retention-updated",
        "The desired retention was changed; the reports are computed again.",
        "ui-reports",
    ),
    entry(
        "reports-retention-update-failed",
        "Could not change the desired retention: { $error }",
        "ui-reports",
    ),
    entry(
        "ui-settings-remember-vault-failed",
        "Could not remember the vault: { $error }",
        "ui-settings",
    ),
    entry(
        "ui-settings-calibrated-saved",
        "The starting difficulty setting was saved; new cards use it from their first answer.",
        "ui-settings",
    ),
    entry(
        "ui-settings-calibrated-save-failed",
        "Could not save the starting difficulty setting: { $error }",
        "ui-settings",
    ),
    entry(
        "ui-settings-logs-opened",
        "Opened the logs folder { $dir }.",
        "ui-settings",
    ),
    entry(
        "ui-settings-logs-open-failed",
        "Could not open the logs folder: { $error }",
        "ui-settings",
    ),
];
