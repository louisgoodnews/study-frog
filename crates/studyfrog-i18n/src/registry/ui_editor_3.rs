//! The `ui-editor` entries of the key registry, part 3 (EPIC-087). Generated from `locales/en`.

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-editor` area (part 3).
pub const ENTRIES: &[KeyEntry] = &[
    entry("ui-editor-title-label", "Title", "ui-editor"),
    entry(
        "ui-editor-status-not-saved",
        "Not saved: { $error }",
        "ui-editor",
    ),
    entry("ui-editor-status-saving", "saving…", "ui-editor"),
    entry("ui-editor-status-unsaved", "unsaved changes", "ui-editor"),
    entry("ui-editor-copy-key", "Copy key", "ui-editor"),
    entry("ui-editor-copy-key-hint", "Copy { $key }", "ui-editor"),
    entry(
        "ui-editor-copy-key-clipboard-hint",
        "Copies the item's key to the clipboard.",
        "ui-editor",
    ),
    entry("ui-editor-toolbar-back", "Back", "ui-editor"),
    entry(
        "ui-editor-toolbar-back-hint",
        "Closes the editor and goes back to the list.",
        "ui-editor",
    ),
    entry("ui-editor-toolbar-more", "More actions", "ui-editor"),
    entry(
        "ui-editor-toolbar-more-hint",
        "Shows the less common actions.",
        "ui-editor",
    ),
    entry("ui-editor-toolbar-revert", "Revert", "ui-editor"),
    entry(
        "ui-editor-toolbar-revert-hint",
        "Discards the unsaved changes and returns to the saved text.",
        "ui-editor",
    ),
    entry("ui-editor-toolbar-reload", "Reload from disk", "ui-editor"),
    entry(
        "ui-editor-toolbar-reload-hint",
        "Replaces the text with the file as it is on disk.",
        "ui-editor",
    ),
    entry(
        "ui-editor-toolbar-export-pdf",
        "Export to PDF…",
        "ui-editor",
    ),
    entry(
        "ui-editor-toolbar-export-pdf-hint",
        "Writes this as a PDF file you choose.",
        "ui-editor",
    ),
    entry("ui-editor-toolbar-delete", "Delete item…", "ui-editor"),
    entry(
        "ui-editor-toolbar-delete-hint",
        "Deletes this item after you confirm.",
        "ui-editor",
    ),
    entry("ui-editor-toolbar-keep-mine", "Keep mine", "ui-editor"),
    entry(
        "ui-editor-toolbar-keep-mine-hint",
        "Keeps your version and drops the one on disk.",
        "ui-editor",
    ),
    entry("ui-editor-untitled-item", "Untitled item", "ui-editor"),
    entry(
        "ui-editor-extract-button",
        "Extract / Sync { $count } card(s)…",
        "ui-editor",
    ),
    entry(
        "ui-editor-extract-button-hint",
        "Make or update the cards and questions written inline in this note",
        "ui-editor",
    ),
    entry("ui-editor-extract-change-new", "new", "ui-editor"),
    entry("ui-editor-extract-change-updated", "updated", "ui-editor"),
    entry(
        "ui-editor-extract-change-unchanged",
        "unchanged",
        "ui-editor",
    ),
    entry("ui-editor-extract-kind-card", "Card", "ui-editor"),
    entry("ui-editor-extract-kind-question", "Question", "ui-editor"),
    entry(
        "ui-editor-extract-entry-front",
        "{ $kind }: { $front }",
        "ui-editor",
    ),
    entry(
        "ui-editor-extract-entry-heading",
        "(under { $heading })",
        "ui-editor",
    ),
    entry(
        "ui-editor-extract-summary",
        "{ $new } new, { $updated } updated, { $unchanged } unchanged, in the stack { $folder }. Each links back to [[{ $title }]].",
        "ui-editor",
    ),
];
