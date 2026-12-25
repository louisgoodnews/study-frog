//! Indirect and plural UI registry entries, part 9 (EPIC-087).

use super::KeyEntry;
use crate::registry::entry;

/// Registry entries of indirect and plural UI strings, part 9.
pub const ENTRIES: &[KeyEntry] = &[
    entry(
        "ui-misc-run-time-line-rate",
        "{ $pacing }, used { $used }, { $rate } answers a minute",
        "ui-misc",
    ),
    entry(
        "ui-misc-contrast-range-error",
        "Choose { $lo } to { $hi } items for a contrastive drill.",
        "ui-misc",
    ),
    entry(
        "ui-misc-contrast-saved",
        "Kept the distinction in { $targets }.",
        "ui-misc",
    ),
    entry("ui-misc-focus-break-over", "The break is over.", "ui-misc"),
    entry(
        "ui-misc-focus-recorded",
        "Focus block of { $minutes } min recorded; { $today } min today.",
        "ui-misc",
    ),
    entry(
        "ui-misc-focus-recorded-towards",
        "Focus block of { $minutes } min recorded towards \"{ $title }\"; { $today } min today.",
        "ui-misc",
    ),
    entry(
        "ui-misc-focus-record-failed",
        "Could not record the focus block: { $error }",
        "ui-misc",
    ),
    entry("ui-misc-focus-diary-draft", "{ $n ->", "ui-misc"),
];
