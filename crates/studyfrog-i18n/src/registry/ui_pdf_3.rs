//! The `ui-pdf` entries of the key registry, part 3 (EPIC-087).

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-pdf` area (part 3).
pub const ENTRIES: &[KeyEntry] = &[
    entry("ui-pdf-side-outline", "Outline", "ui-pdf"),
    entry("ui-pdf-side-pages", "Pages", "ui-pdf"),
    entry("ui-pdf-side-notes", "Notes", "ui-pdf"),
    entry("ui-pdf-side-extract", "Extract", "ui-pdf"),
    entry("ui-pdf-side-hide", "Hide", "ui-pdf"),
    entry(
        "ui-pdf-side-show-hint",
        "Shows this panel beside the page.",
        "ui-pdf",
    ),
    entry("ui-pdf-copy-selection", "Copy selection", "ui-pdf"),
    entry(
        "ui-pdf-copy-selection-hint",
        "Copies the selected text.",
        "ui-pdf",
    ),
    entry("ui-pdf-choose-stack", "Choose a stack", "ui-pdf"),
    entry("ui-pdf-stack-for-note", "Stack for the note", "ui-pdf"),
    entry(
        "ui-pdf-review-title",
        "Convert handwriting, page { $page }",
        "ui-pdf",
    ),
    entry(
        "ui-pdf-review-instructions",
        "Type the text of the handwriting as Markdown. Nothing is saved until you press Save.",
        "ui-pdf",
    ),
    entry("ui-pdf-review-hint", "Text of the handwriting", "ui-pdf"),
    entry("ui-pdf-review-save", "Save", "ui-pdf"),
    entry(
        "ui-pdf-review-save-hint",
        "Writes the note in the chosen stack, linked to this page.",
        "ui-pdf",
    ),
    entry(
        "ui-pdf-review-cancel-hint",
        "Closes this review. Nothing is written and the handwriting stays.",
        "ui-pdf",
    ),
    entry("ui-pdf-nav-prev", "Previous", "ui-pdf"),
    entry(
        "ui-pdf-nav-prev-hint",
        "Goes to the previous one.",
        "ui-pdf",
    ),
    entry("ui-pdf-nav-page-a11y", "Page number", "ui-pdf"),
    entry("ui-pdf-nav-of-pages", "of { $total }", "ui-pdf"),
    entry("ui-pdf-nav-next", "Next", "ui-pdf"),
    entry("ui-pdf-nav-next-hint", "Goes to the next one.", "ui-pdf"),
    entry("ui-pdf-zoom-fit", "Fit", "ui-pdf"),
    entry("ui-pdf-zoom-percent", "{ $percent } %", "ui-pdf"),
    entry("ui-pdf-fit-width", "Fit width", "ui-pdf"),
    entry(
        "ui-pdf-fit-width-hint",
        "Scales the page to the width of the window.",
        "ui-pdf",
    ),
    entry("ui-pdf-fit-page", "Fit page", "ui-pdf"),
    entry(
        "ui-pdf-fit-page-hint",
        "Scales the whole page to fit the window.",
        "ui-pdf",
    ),
    entry("ui-pdf-arrange-turn-left", "Turn left", "ui-pdf"),
    entry("ui-pdf-arrange-turn-right", "Turn right", "ui-pdf"),
    entry("ui-pdf-arrange-move-earlier", "Move earlier", "ui-pdf"),
    entry("ui-pdf-arrange-move-later", "Move later", "ui-pdf"),
    entry(
        "ui-pdf-arrange-action-hint",
        "Arranges the pages this way.",
        "ui-pdf",
    ),
    entry(
        "ui-pdf-arrange-delete-ask",
        "Take this page out of the new file? Undo brings it back.",
        "ui-pdf",
    ),
    entry("ui-pdf-arrange-delete-confirm", "Delete it", "ui-pdf"),
    entry(
        "ui-pdf-arrange-delete-confirm-hint",
        "Takes the chosen page out of the new file.",
        "ui-pdf",
    ),
    entry("ui-pdf-arrange-keep", "Keep it", "ui-pdf"),
    entry(
        "ui-pdf-arrange-keep-hint",
        "Keeps the chosen page.",
        "ui-pdf",
    ),
    entry("ui-pdf-arrange-delete", "Delete page", "ui-pdf"),
    entry(
        "ui-pdf-arrange-delete-hint",
        "Asks you to confirm before the chosen page is taken out.",
        "ui-pdf",
    ),
];
