//! The `ui-pdf` entries of the key registry, part 5 (EPIC-087).

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-pdf` area (part 5).
pub const ENTRIES: &[KeyEntry] = &[
    entry("ui-pdf-pictures-heading", "Pictures", "ui-pdf"),
    entry(
        "ui-pdf-pictures-save",
        "Save the pictures of this page",
        "ui-pdf",
    ),
    entry(
        "ui-pdf-pictures-save-hint",
        "Saves the pictures on this page to files.",
        "ui-pdf",
    ),
    entry("ui-pdf-pictures-snapshot", "Snapshot of a region", "ui-pdf"),
    entry(
        "ui-pdf-pictures-snapshot-hint",
        "Then drag a rectangle on the page",
        "ui-pdf",
    ),
    entry(
        "ui-pdf-pictures-occlusion",
        "Occlusion card from { $path }",
        "ui-pdf",
    ),
    entry(
        "ui-pdf-pictures-occlusion-hint",
        "Makes a picture-mask card from this part of the page.",
        "ui-pdf",
    ),
    entry("ui-pdf-pictures-copy-md", "Copy Markdown", "ui-pdf"),
    entry(
        "ui-pdf-pictures-copy-md-hint",
        "Copies this as Markdown text.",
        "ui-pdf",
    ),
    entry(
        "ui-pdf-pictures-include",
        "Put these pictures at the end of the note",
        "ui-pdf",
    ),
    entry("ui-pdf-sourced-heading", "Made from this PDF", "ui-pdf"),
    entry("ui-pdf-sourced-empty", "Nothing yet.", "ui-pdf"),
    entry(
        "ui-pdf-sourced-item-page",
        "page { $page } - { $title }",
        "ui-pdf",
    ),
    entry("ui-pdf-sourced-open-hint", "Opens this item.", "ui-pdf"),
    entry("ui-pdf-notes-kind-note", "Note, page { $page }", "ui-pdf"),
    entry(
        "ui-pdf-notes-kind-highlight",
        "Highlight, page { $page }",
        "ui-pdf",
    ),
    entry(
        "ui-pdf-notes-jump-hint",
        "Jumps to this mark on the page.",
        "ui-pdf",
    ),
    entry("ui-pdf-notes-card", "Card", "ui-pdf"),
    entry("ui-pdf-notes-question", "Question", "ui-pdf"),
    entry(
        "ui-pdf-notes-draft-hint",
        "Starts a new draft of this kind from the selected text.",
        "ui-pdf",
    ),
    entry(
        "ui-pdf-notes-delete-ask",
        "Delete this note? It cannot be undone.",
        "ui-pdf",
    ),
    entry("ui-pdf-notes-delete-confirm", "Delete it", "ui-pdf"),
    entry(
        "ui-pdf-notes-delete-confirm-hint",
        "Deletes this note from the PDF for good.",
        "ui-pdf",
    ),
    entry("ui-pdf-notes-keep", "Keep it", "ui-pdf"),
    entry("ui-pdf-notes-keep-hint", "Keeps this note.", "ui-pdf"),
    entry("ui-pdf-notes-delete", "Delete", "ui-pdf"),
    entry(
        "ui-pdf-notes-delete-hint",
        "Asks you to confirm before this note is deleted.",
        "ui-pdf",
    ),
    entry(
        "ui-pdf-notes-moved",
        "The text is now on page { $page }.",
        "ui-pdf",
    ),
    entry(
        "ui-pdf-notes-missing",
        "The text is no longer in this PDF.",
        "ui-pdf",
    ),
    entry("ui-pdf-notes-placeholder", "Add a note", "ui-pdf"),
    entry(
        "ui-pdf-notes-field-a11y",
        "Note for page { $page }",
        "ui-pdf",
    ),
    entry("ui-pdf-notes-mark-with", "Mark with", "ui-pdf"),
    entry("ui-pdf-notes-highlight", "Highlight selection", "ui-pdf"),
    entry(
        "ui-pdf-notes-highlight-hint",
        "Highlights the selected text.",
        "ui-pdf",
    ),
    entry("ui-pdf-notes-place", "Place note", "ui-pdf"),
    entry(
        "ui-pdf-notes-place-hint",
        "Then click the page where the note belongs",
        "ui-pdf",
    ),
    entry(
        "ui-pdf-notes-empty",
        "No highlights or notes yet. Select text and press Highlight selection, or press Place note.",
        "ui-pdf",
    ),
];
