//! The `ui-pdf` entries of the key registry, part 4 (EPIC-087).

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-pdf` area (part 4).
pub const ENTRIES: &[KeyEntry] = &[
    entry("ui-pdf-arrange-undo", "Undo", "ui-pdf"),
    entry(
        "ui-pdf-arrange-undo-hint",
        "Undoes the last change.",
        "ui-pdf",
    ),
    entry("ui-pdf-arrange-reset", "Start over", "ui-pdf"),
    entry(
        "ui-pdf-arrange-reset-hint",
        "Starts again from the beginning.",
        "ui-pdf",
    ),
    entry("ui-pdf-arrange-add", "Add a PDF ...", "ui-pdf"),
    entry("ui-pdf-arrange-add-hint", "Adds a PDF file here.", "ui-pdf"),
    entry("ui-pdf-arrange-name", "Name of the new file", "ui-pdf"),
    entry("ui-pdf-arrange-prop-title", "Title", "ui-pdf"),
    entry("ui-pdf-arrange-prop-author", "Author", "ui-pdf"),
    entry("ui-pdf-arrange-prop-subject", "Subject", "ui-pdf"),
    entry(
        "ui-pdf-arrange-include-marks",
        "Write my highlights and notes into the copy",
        "ui-pdf",
    ),
    entry("ui-pdf-arrange-save", "Save as new file", "ui-pdf"),
    entry(
        "ui-pdf-arrange-save-hint",
        "Saves the changes as a new file, keeping the old one.",
        "ui-pdf",
    ),
    entry(
        "ui-pdf-arrange-ranges",
        "Split the original at pages (for example 1-3, 4-9)",
        "ui-pdf",
    ),
    entry("ui-pdf-arrange-split", "Split into files", "ui-pdf"),
    entry(
        "ui-pdf-arrange-split-hint",
        "Splits this note into one file per section.",
        "ui-pdf",
    ),
    entry("ui-pdf-arrange-writing", "Writing ...", "ui-pdf"),
    entry(
        "ui-pdf-arrange-heading",
        "Arrange pages into a new file",
        "ui-pdf",
    ),
    entry(
        "ui-pdf-arrange-intro",
        "The original is never changed. Turn, move or drop pages, add another PDF, then save under a new name.",
        "ui-pdf",
    ),
    entry("ui-pdf-draft-heading", "Card or question", "ui-pdf"),
    entry("ui-pdf-draft-card", "Card from selection", "ui-pdf"),
    entry("ui-pdf-draft-question", "Question from selection", "ui-pdf"),
    entry(
        "ui-pdf-draft-start-hint",
        "Makes a card of this kind from the selection.",
        "ui-pdf",
    ),
    entry("ui-pdf-draft-front", "Front", "ui-pdf"),
    entry("ui-pdf-draft-back", "Back", "ui-pdf"),
    entry("ui-pdf-draft-prompt", "Prompt", "ui-pdf"),
    entry("ui-pdf-draft-reference", "Reference answer", "ui-pdf"),
    entry(
        "ui-pdf-draft-new-card",
        "New card from page { $page }",
        "ui-pdf",
    ),
    entry(
        "ui-pdf-draft-new-question",
        "New question from page { $page }",
        "ui-pdf",
    ),
    entry("ui-pdf-draft-make", "Make it", "ui-pdf"),
    entry("ui-pdf-draft-make-hint", "Makes it.", "ui-pdf"),
    entry(
        "ui-pdf-extract-from-page",
        "From page { $page } to page",
        "ui-pdf",
    ),
    entry(
        "ui-pdf-extract-use-selection",
        "Use the { $count } selected words instead",
        "ui-pdf",
    ),
    entry("ui-pdf-extract-title", "Title (optional)", "ui-pdf"),
    entry("ui-pdf-extract-make", "Make note", "ui-pdf"),
    entry(
        "ui-pdf-extract-make-hint",
        "Makes a note from this text.",
        "ui-pdf",
    ),
    entry(
        "ui-pdf-extract-heading",
        "Make a note from the text",
        "ui-pdf",
    ),
    entry(
        "ui-pdf-extract-intro",
        "The note keeps a link back to the page.",
        "ui-pdf",
    ),
    entry(
        "ui-pdf-extract-assistant-hint",
        "Opens the assistant with these pages as extra reading; nothing is sent until you press Send",
        "ui-pdf",
    ),
    entry(
        "ui-pdf-extract-assistant",
        "Ask the assistant about these pages",
        "ui-pdf",
    ),
];
