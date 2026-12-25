//! The `ui-pdf` entries of the key registry, part 6 (EPIC-087).

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-pdf` area (part 6).
pub const ENTRIES: &[KeyEntry] = &[
    entry("ui-pdf-page-text-heading", "Text of this page", "ui-pdf"),
    entry(
        "ui-pdf-page-text-image",
        "This page is a picture and has no text.",
        "ui-pdf",
    ),
    entry("ui-pdf-page-text-empty", "This page has no text.", "ui-pdf"),
    entry("ui-pdf-page-text-reading", "Reading the page ...", "ui-pdf"),
    entry(
        "ui-pdf-side-no-outline",
        "This PDF has no outline.",
        "ui-pdf",
    ),
    entry(
        "ui-pdf-side-outline-hint",
        "Goes to this part of the document.",
        "ui-pdf",
    ),
    entry("ui-pdf-split-prev-hint", "Previous page", "ui-pdf"),
    entry(
        "ui-pdf-split-page-frac",
        "p. { $page } / { $total }",
        "ui-pdf",
    ),
    entry("ui-pdf-split-next-hint", "Next page", "ui-pdf"),
    entry("ui-pdf-split-anchor-btn", "📍 p. { $page }", "ui-pdf"),
    entry("ui-pdf-split-jump-hint", "Jump to highlight", "ui-pdf"),
    entry(
        "ui-pdf-split-close-hint",
        "Close split view (Alt+W)",
        "ui-pdf",
    ),
    entry(
        "ui-pdf-split-jump-btn",
        "📖 Jump to PDF (p. { $page })",
        "ui-pdf",
    ),
    entry(
        "ui-pdf-split-jump-btn-hint",
        "Shows the source of this card in the PDF beside it.",
        "ui-pdf",
    ),
    entry("ui-pdf-split-source-other", "Source: { $source }", "ui-pdf"),
    entry("ui-pdf-split-source", "Source", "ui-pdf"),
    entry(
        "ui-pdf-split-source-page",
        "Source, page { $page }",
        "ui-pdf",
    ),
    entry(
        "ui-pdf-split-source-hint",
        "Opens the source of this card in the PDF.",
        "ui-pdf",
    ),
    entry("ui-pdf-split-opening", "Opening PDF viewer…", "ui-pdf"),
    entry(
        "ui-pdf-split-load-error",
        "Unable to load PDF: { $error }",
        "ui-pdf",
    ),
    entry("ui-pdf-split-close", "Close split", "ui-pdf"),
    entry(
        "ui-pdf-split-close-btn-hint",
        "Closes the split view.",
        "ui-pdf",
    ),
    entry("ui-pdf-split-loading-page", "Loading page…", "ui-pdf"),
];
