//! The `ui-pdf` entries of the key registry, part 1 (EPIC-087).

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-pdf` area (part 1).
pub const ENTRIES: &[KeyEntry] = &[
    entry("ui-pdf-cancel", "Cancel", "ui-pdf"),
    entry("ui-pdf-close", "Close", "ui-pdf"),
    entry(
        "ui-pdf-close-no-change-hint",
        "Closes this without making the change.",
        "ui-pdf",
    ),
    entry("ui-pdf-export-cancel-a11y", "Cancel PDF export", "ui-pdf"),
    entry("ui-pdf-export-busy", "Exporting…", "ui-pdf"),
    entry("ui-pdf-export-submit", "Export PDF", "ui-pdf"),
    entry(
        "ui-pdf-export-submit-hint",
        "Exports the PDF with these settings.",
        "ui-pdf",
    ),
    entry("ui-pdf-export-title", "Export to PDF", "ui-pdf"),
    entry("ui-pdf-export-target-wrap", "({ $target })", "ui-pdf"),
    entry("ui-pdf-export-item-fallback", "item", "ui-pdf"),
    entry("ui-pdf-export-target-item", "Item: { $title }", "ui-pdf"),
    entry("ui-pdf-export-target-library", "Entire Library", "ui-pdf"),
    entry("ui-pdf-export-target-stack", "Stack: { $folder }", "ui-pdf"),
    entry(
        "ui-pdf-export-target-selection",
        "{ $count } items selected",
        "ui-pdf",
    ),
    entry("ui-pdf-export-page-size", "Page size:", "ui-pdf"),
    entry("ui-pdf-export-size-a4", "A4", "ui-pdf"),
    entry("ui-pdf-export-size-a4-a11y", "Page size: A4", "ui-pdf"),
    entry("ui-pdf-export-size-letter", "US Letter", "ui-pdf"),
    entry(
        "ui-pdf-export-size-letter-a11y",
        "Page size: US Letter",
        "ui-pdf",
    ),
    entry("ui-pdf-export-margins", "Margins:", "ui-pdf"),
    entry("ui-pdf-export-margins-normal", "Normal", "ui-pdf"),
    entry(
        "ui-pdf-export-margins-normal-a11y",
        "Margins: Normal 54 points",
        "ui-pdf",
    ),
    entry("ui-pdf-export-margins-narrow", "Narrow", "ui-pdf"),
    entry(
        "ui-pdf-export-margins-narrow-a11y",
        "Margins: Narrow 36 points",
        "ui-pdf",
    ),
    entry("ui-pdf-export-margins-wide", "Wide", "ui-pdf"),
    entry(
        "ui-pdf-export-margins-wide-a11y",
        "Margins: Wide 72 points",
        "ui-pdf",
    ),
    entry("ui-pdf-export-font-size", "Font size:", "ui-pdf"),
    entry("ui-pdf-export-font-pt", "{ $size } pt", "ui-pdf"),
    entry(
        "ui-pdf-export-font-pt-a11y",
        "Font size: { $size } points",
        "ui-pdf",
    ),
    entry("ui-pdf-export-title-page", "Title page", "ui-pdf"),
    entry(
        "ui-pdf-export-title-page-a11y",
        "Include title page",
        "ui-pdf",
    ),
    entry("ui-pdf-export-toc", "Table of contents", "ui-pdf"),
    entry(
        "ui-pdf-export-toc-a11y",
        "Include table of contents",
        "ui-pdf",
    ),
    entry("ui-pdf-export-page-numbers", "Page numbers", "ui-pdf"),
    entry(
        "ui-pdf-export-page-numbers-a11y",
        "Include page numbers",
        "ui-pdf",
    ),
    entry(
        "ui-pdf-export-show-answers",
        "Card/question answers",
        "ui-pdf",
    ),
    entry(
        "ui-pdf-export-show-answers-a11y",
        "Include card and question answers",
        "ui-pdf",
    ),
    entry(
        "ui-pdf-export-dest-label",
        "Destination file (.pdf)",
        "ui-pdf",
    ),
    entry("ui-pdf-export-browse", "Browse…", "ui-pdf"),
    entry(
        "ui-pdf-export-browse-hint",
        "Opens a dialog to pick a file or folder.",
        "ui-pdf",
    ),
    entry(
        "ui-pdf-export-browse-a11y",
        "Browse for destination file",
        "ui-pdf",
    ),
];
