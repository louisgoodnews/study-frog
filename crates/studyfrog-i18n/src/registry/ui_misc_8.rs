//! The `ui-misc` entries of the key registry, part 8 (EPIC-087).

use super::KeyEntry;
use crate::registry::entry;

/// Registry entries of the `ui-misc` area, part 8.
pub const ENTRIES: &[KeyEntry] = &[
    entry(
        "ui-misc-search-import-hint",
        "Opens the import dialog: pick a file or folder and see what it holds before importing.",
        "ui-misc",
    ),
    entry("ui-misc-search-named", "{ $name } (Ctrl+F or /)", "ui-misc"),
    entry("ui-misc-search-top-bar", "Search items", "ui-misc"),
    entry("ui-misc-choice-submit", "Submit answer", "ui-misc"),
    entry(
        "ui-misc-choice-submit-hint",
        "Checks the chosen options against the card (Enter).",
        "ui-misc",
    ),
    entry(
        "ui-misc-choice-submit-exam-hint",
        "Submits your choice and locks it.",
        "ui-misc",
    ),
    entry(
        "ui-misc-run-hints",
        "Space shows the answer  ·  1 2 3 4 rate  ·  E M D mark  ·  C comments  ·  Ctrl+E edit  ·  S skip  ·  P pause  ·  Esc stop",
        "ui-misc",
    ),
    entry(
        "ui-misc-run-hints-exam",
        "Exam: write an answer to go on  ·  a submitted answer is locked  ·  no skipping, no going back, no answers shown until the end  ·  P pause",
        "ui-misc",
    ),
    entry("ui-tips-shortcut", "Shortcut: { $key }", "ui-misc"),
    entry(
        "ui-tips-rating-0",
        "Forgot it. It comes back soon.",
        "ui-misc",
    ),
    entry(
        "ui-tips-rating-1",
        "Recalled with effort. It comes back a little later.",
        "ui-misc",
    ),
    entry(
        "ui-tips-rating-2",
        "Recalled well. It comes back after the usual interval.",
        "ui-misc",
    ),
    entry(
        "ui-tips-rating-3",
        "Recalled at once. It comes back much later.",
        "ui-misc",
    ),
    entry(
        "ui-tips-mark-easy",
        "The item felt easy to recall.",
        "ui-misc",
    ),
    entry(
        "ui-tips-mark-medium",
        "The item felt of medium difficulty.",
        "ui-misc",
    ),
    entry(
        "ui-tips-mark-difficult",
        "The item felt difficult.",
        "ui-misc",
    ),
    entry("ui-tips-show-answer", "Shows the answer.", "ui-misc"),
    entry(
        "ui-tips-comments",
        "Shows or hides the comments on this item.",
        "ui-misc",
    ),
    entry(
        "ui-tips-skip",
        "Moves on without rating this item.",
        "ui-misc",
    ),
];
