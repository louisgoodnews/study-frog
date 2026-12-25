//! Wave 3 key registry entries, part 1: backup, diary exec, reports csv, pdf page, case, setup validation.

use super::KeyEntry;
use crate::registry::entry;

/// Wave 3 registry entries, part 1.
pub const ENTRIES: &[KeyEntry] = &[
    entry(
        "ui-modals-backup-saved",
        "Saved { $path } ({ $files }, { $kb } KB)",
        "ui-modals",
    ),
    entry("diary-exec-deleted", "Diary entry deleted.", "ui-diary"),
    entry(
        "diary-exec-mkdir-failed",
        "Could not create diary directory: { $error }",
        "ui-diary",
    ),
    entry(
        "diary-exec-render-failed",
        "Failed to render diary entry: { $error }",
        "ui-diary",
    ),
    entry(
        "diary-exec-write-failed",
        "Failed to write diary entry: { $error }",
        "ui-diary",
    ),
    entry("diary-exec-saved", "Diary entry saved.", "ui-diary"),
    entry(
        "reports-csv-no-folder",
        "No folder was chosen, so the report was not written.",
        "ui-reports",
    ),
    entry(
        "ui-pdf-page-text-failed",
        "Could not read the text of page { $page }: { $error }",
        "ui-pdf",
    ),
    entry(
        "games-case-need-stack",
        "Tick a stack in the What step, or open one in the library, then its case studies.",
        "ui-games",
    ),
    entry(
        "games-case-empty",
        "This stack has no case studies yet.",
        "ui-games",
    ),
    entry(
        "setup-val-must-be-number",
        "{ $what } must be a number",
        "setup",
    ),
    entry("setup-val-field-limit", "the limit", "setup"),
    entry(
        "setup-val-limit-min",
        "the limit must be at least 1",
        "setup",
    ),
    entry("setup-val-field-familiarity", "the familiarity", "setup"),
    entry(
        "setup-val-fam-range",
        "familiarity runs from 1 to 100 percent",
        "setup",
    ),
    entry("setup-val-field-diff-min", "the lowest difficulty", "setup"),
    entry(
        "setup-val-field-diff-max",
        "the highest difficulty",
        "setup",
    ),
    entry(
        "setup-val-diff-range",
        "difficulty runs from 1 to 10, lowest first",
        "setup",
    ),
    entry(
        "setup-val-countdown-int",
        "the minutes of a countdown must be a whole number",
        "setup",
    ),
    entry(
        "setup-val-countdown-range",
        "a countdown runs from { $min } to { $max } minutes",
        "setup",
    ),
];
