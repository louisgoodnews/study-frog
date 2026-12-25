//! Wave 2 key registry entries, part 10: PDF notices and errors.

use super::KeyEntry;
use crate::registry::entry;

/// Wave 2 registry entries, part 10.
pub const ENTRIES: &[KeyEntry] = &[
    entry(
        "ui-pdf-review-no-ink",
        "This page has no handwriting to convert.",
        "ui-pdf",
    ),
    entry(
        "ui-pdf-review-need-stack",
        "Choose the stack it goes into.",
        "ui-pdf",
    ),
    entry(
        "ui-pdf-review-need-text",
        "Type the text of the handwriting first.",
        "ui-pdf",
    ),
    entry("ui-pdf-made-item", "Made { $title }.", "ui-pdf"),
    entry(
        "ui-pdf-review-save-failed",
        "The note could not be saved: { $error }. Your text is kept; press Save to try again.",
        "ui-pdf",
    ),
    entry(
        "ui-pdf-ink-save-failed",
        "Could not save the ink: { $error }",
        "ui-pdf",
    ),
    entry(
        "ui-pdf-ink-page-full",
        "This page already holds { $max } strokes, the most one page can hold. Erase some to write more.",
        "ui-pdf",
    ),
    entry(
        "ui-pdf-ink-file-full",
        "This PDF already holds { $max } strokes, the most one file can hold. Erase some to write more.",
        "ui-pdf",
    ),
    entry(
        "ui-pdf-arrange-file-failed",
        "Could not use that file: { $error }",
        "ui-pdf",
    ),
    entry("ui-pdf-arrange-splitted", "{ $n ->", "ui-pdf"),
    entry(
        "ui-pdf-draft-need-passage",
        "Select some words or highlight a passage first.",
        "ui-pdf",
    ),
    entry(
        "ui-pdf-draft-make-failed",
        "Could not make it: { $error }",
        "ui-pdf",
    ),
    entry(
        "ui-pdf-export-summary",
        "Exported { $pages } ({ $items }) to { $path }.",
        "ui-pdf",
    ),
    entry("ui-pdf-export-default-stem", "PDF Export", "ui-pdf"),
    entry("ui-pdf-export-toast-title", "PDF exported", "ui-pdf"),
    entry("ui-pdf-export-toast-detail", "Saved to { $path }", "ui-pdf"),
    entry(
        "ui-pdf-export-failed",
        "Export failed: { $error }",
        "ui-pdf",
    ),
    entry(
        "ui-pdf-export-need-dest",
        "Choose a destination file name.",
        "ui-pdf",
    ),
    entry(
        "ui-pdf-extract-need-stack",
        "Choose the stack the note goes into.",
        "ui-pdf",
    ),
    entry(
        "ui-pdf-extract-need-selection",
        "Select some words on the page first.",
        "ui-pdf",
    ),
    entry(
        "ui-pdf-extract-made-note",
        "Made the note { $title }.",
        "ui-pdf",
    ),
    entry(
        "ui-pdf-extract-make-failed",
        "Could not make the note: { $error }",
        "ui-pdf",
    ),
    entry(
        "ui-pdf-link-unsupported",
        "A link of this kind is not opened: { $uri }",
        "ui-pdf",
    ),
    entry(
        "ui-pdf-marks-save-failed",
        "Could not save the notes: { $error }",
        "ui-pdf",
    ),
    entry(
        "ui-pdf-search-failed",
        "Search failed: { $error }",
        "ui-pdf",
    ),
];
