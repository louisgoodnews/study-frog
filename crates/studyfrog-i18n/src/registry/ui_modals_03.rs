//! Part 03 of the `ui-modals` entries of the key registry (EPIC-087).

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-modals` area (part 03).
pub(super) const ENTRIES: &[KeyEntry] = &[
    entry("ui-modals-csv-enc-latin1", "Latin-1", "ui-modals"),
    entry("ui-modals-csv-enc-utf8", "UTF-8", "ui-modals"),
    entry("ui-modals-csv-encoding", "Text encoding", "ui-modals"),
    entry(
        "ui-modals-csv-header",
        "The first row names the columns",
        "ui-modals",
    ),
    entry(
        "ui-modals-csv-heading",
        "How the file is read (CSV)",
        "ui-modals",
    ),
    entry(
        "ui-modals-csv-problems-count",
        "{ $count } problem(s); those rows are left out:",
        "ui-modals",
    ),
    entry(
        "ui-modals-csv-problems-more",
        "… and { $count } more (all are in the message for the AI)",
        "ui-modals",
    ),
    entry("ui-modals-csv-sample-rows", "Sample Rows:", "ui-modals"),
    entry("ui-modals-delete", "Delete", "ui-modals"),
    entry(
        "ui-modals-delete-ask",
        "Move \"{ $title }\" to the trash? You can restore it from the trash for 30 days.",
        "ui-modals",
    ),
    entry(
        "ui-modals-delete-hint",
        "Moves it to the trash, after you confirm.",
        "ui-modals",
    ),
    entry("ui-modals-delete-title", "Delete item", "ui-modals"),
    entry("ui-modals-discard-confirm", "Discard", "ui-modals"),
    entry(
        "ui-modals-discard-confirm-hint",
        "Throws away the changes and closes.",
        "ui-modals",
    ),
    entry("ui-modals-discard-keep", "Keep editing", "ui-modals"),
    entry(
        "ui-modals-discard-keep-hint",
        "Goes back to editing without discarding.",
        "ui-modals",
    ),
    entry("ui-modals-discard-lost", "It will be lost.", "ui-modals"),
    entry(
        "ui-modals-discard-title",
        "Discard what you wrote?",
        "ui-modals",
    ),
    entry("ui-modals-edit-answer-hint", "answer text", "ui-modals"),
    entry("ui-modals-edit-card", "Edit Card", "ui-modals"),
    entry(
        "ui-modals-edit-keys-hint",
        "Ctrl+Enter to save · Esc to cancel",
        "ui-modals",
    ),
    entry("ui-modals-edit-note", "Edit Note", "ui-modals"),
    entry(
        "ui-modals-edit-open-full",
        "Open in full editor ↗",
        "ui-modals",
    ),
    entry(
        "ui-modals-edit-open-full-hint",
        "Opens this in the full editor.",
        "ui-modals",
    ),
    entry("ui-modals-edit-prompt-hint", "prompt text", "ui-modals"),
    entry("ui-modals-edit-question", "Edit Question", "ui-modals"),
    entry("ui-modals-edit-save", "Save changes", "ui-modals"),
    entry(
        "ui-modals-edit-save-hint",
        "Saves the changes to this item.",
        "ui-modals",
    ),
    entry("ui-modals-edit-saving", "Saving…", "ui-modals"),
    entry("ui-modals-edit-stack", "Edit Stack", "ui-modals"),
];
