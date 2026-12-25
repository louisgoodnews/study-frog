//! The `ui-misc` entries of the key registry, part 4 (EPIC-087).

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-misc` area (part 4).
pub const ENTRIES: &[KeyEntry] = &[
    entry("ui-misc-focus-log-diary", "Log in Diary…", "ui-misc"),
    entry(
        "ui-misc-focus-log-diary-hint",
        "Writes this study session into the diary.",
        "ui-misc",
    ),
    entry("ui-misc-focus-dismiss", "Dismiss the focus card", "ui-misc"),
    entry(
        "ui-misc-focus-dismiss-hint",
        "Hides the focus card.",
        "ui-misc",
    ),
    entry("ui-misc-help-prev-page", "Previous page", "ui-misc"),
    entry(
        "ui-misc-help-prev-page-hint",
        "Goes to the page before this one.",
        "ui-misc",
    ),
    entry("ui-misc-help-back-to", "Back to { $screen }", "ui-misc"),
    entry("ui-misc-help-back-to-hint", "Goes back to this.", "ui-misc"),
    entry("ui-misc-help-copy", "Copy to my pages", "ui-misc"),
    entry(
        "ui-misc-help-copy-hint",
        "Supplied pages are read-only; a copy is yours to change.",
        "ui-misc",
    ),
    entry("ui-misc-edit", "Edit", "ui-misc"),
    entry("ui-misc-edit-hint", "Opens this for editing.", "ui-misc"),
    entry("ui-misc-help-delete", "Delete", "ui-misc"),
    entry(
        "ui-misc-help-delete-hint",
        "Deletes this page of your own help after you confirm.",
        "ui-misc",
    ),
    entry(
        "ui-misc-help-delete-confirm",
        "Delete this page for good?",
        "ui-misc",
    ),
    entry("ui-misc-help-delete-yes", "Delete page", "ui-misc"),
    entry(
        "ui-misc-help-delete-yes-hint",
        "Deletes this page.",
        "ui-misc",
    ),
    entry("ui-misc-help-delete-keep", "Keep it", "ui-misc"),
    entry(
        "ui-misc-help-delete-keep-hint",
        "Keeps it as it is.",
        "ui-misc",
    ),
    entry(
        "ui-misc-help-no-hits",
        "No page mentions \"{ $query }\".",
        "ui-misc",
    ),
    entry("ui-misc-help-open-hint", "Opens this help page.", "ui-misc"),
    entry(
        "ui-misc-help-screen-welcome",
        "the vault chooser",
        "ui-misc",
    ),
    entry("ui-misc-help-screen-editor", "the item", "ui-misc"),
    entry("ui-misc-help-screen-pdf", "the PDF", "ui-misc"),
    entry("ui-misc-help-title", "Help", "ui-misc"),
    entry("ui-misc-help-search-hint", "Search help", "ui-misc"),
    entry(
        "ui-misc-help-missing",
        "This page no longer exists.",
        "ui-misc",
    ),
    entry("ui-misc-help-edit-heading", "Edit your page", "ui-misc"),
    entry("ui-misc-help-new-heading", "New page", "ui-misc"),
    entry(
        "ui-misc-help-edit-note",
        "Kept as a Markdown file in the wiki folder of your vault. Link to a help page with [[id]], for example [[library]].",
        "ui-misc",
    ),
    entry("ui-misc-help-page-name", "Page name", "ui-misc"),
    entry(
        "ui-misc-help-page-name-hint",
        "File name, without .md",
        "ui-misc",
    ),
    entry("ui-misc-help-page-text", "Page text", "ui-misc"),
    entry("ui-misc-saving", "Saving…", "ui-misc"),
    entry("ui-misc-help-save", "Save page", "ui-misc"),
    entry("ui-misc-help-save-hint", "Saves this help page.", "ui-misc"),
];
