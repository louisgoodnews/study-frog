//! The `ui-pdf` entries of the key registry, part 2 (EPIC-087).

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-pdf` area (part 2).
pub const ENTRIES: &[KeyEntry] = &[
    entry("ui-pdf-preview-heading", "Document Preview", "ui-pdf"),
    entry("ui-pdf-preview-updating", "Updating…", "ui-pdf"),
    entry("ui-pdf-preview-pages", "{ $n ->", "ui-pdf"),
    entry("ui-pdf-preview-items", "{ $n ->", "ui-pdf"),
    entry("ui-pdf-preview-counts", "{ $pages }, { $items }", "ui-pdf"),
    entry("ui-pdf-preview-none", "No preview available yet.", "ui-pdf"),
    entry(
        "ui-pdf-preview-empty",
        "This export contains no printable pages.",
        "ui-pdf",
    ),
    entry("ui-pdf-preview-page-num", "Page { $page }", "ui-pdf"),
    entry("ui-pdf-ink-label", "Ink", "ui-pdf"),
    entry("ui-pdf-ink-write", "Write", "ui-pdf"),
    entry(
        "ui-pdf-ink-write-hint",
        "Then drag with a mouse or pen on the page. Word selection is off while writing.",
        "ui-pdf",
    ),
    entry("ui-pdf-ink-erase", "Erase", "ui-pdf"),
    entry(
        "ui-pdf-ink-erase-hint",
        "Then click a stroke to remove it.",
        "ui-pdf",
    ),
    entry("ui-pdf-ink-undo", "Undo", "ui-pdf"),
    entry(
        "ui-pdf-ink-undo-hint",
        "Removes the last stroke on this page.",
        "ui-pdf",
    ),
    entry("ui-pdf-ink-clear", "Clear page", "ui-pdf"),
    entry(
        "ui-pdf-ink-clear-hint",
        "Removes every stroke on this page.",
        "ui-pdf",
    ),
    entry("ui-pdf-ink-convert-page", "Convert page", "ui-pdf"),
    entry(
        "ui-pdf-ink-convert-page-hint",
        "Opens a review: type the text of this page's handwriting, then Save makes a note.",
        "ui-pdf",
    ),
    entry(
        "ui-pdf-link-ask",
        "This PDF links to { $url }. Open it in your browser?",
        "ui-pdf",
    ),
    entry("ui-pdf-link-open", "Open", "ui-pdf"),
    entry(
        "ui-pdf-link-open-hint",
        "Opens the link in your browser.",
        "ui-pdf",
    ),
    entry("ui-pdf-link-dismiss", "Do not open", "ui-pdf"),
    entry(
        "ui-pdf-link-dismiss-hint",
        "Closes without opening the file.",
        "ui-pdf",
    ),
    entry("ui-pdf-page-of", "Page { $page } of { $total }", "ui-pdf"),
    entry(
        "ui-pdf-none-open",
        "No PDF is open. Choose one from the search or the library.",
        "ui-pdf",
    ),
    entry(
        "ui-pdf-show-error",
        "This PDF cannot be shown: { $error }",
        "ui-pdf",
    ),
    entry("ui-pdf-opening", "Opening the file ...", "ui-pdf"),
    entry("ui-pdf-scanned-notice", "{ $n ->", "ui-pdf"),
    entry("ui-pdf-more", "More…", "ui-pdf"),
    entry(
        "ui-pdf-more-hint",
        "Back to the library, zoom, search hits, copy, arrange pages and the side panels.",
        "ui-pdf",
    ),
    entry("ui-pdf-panels", "Panels…", "ui-pdf"),
    entry(
        "ui-pdf-panels-hint",
        "Shows or hides the side panels: outline, pages, notes and extracts.",
        "ui-pdf",
    ),
    entry("ui-pdf-back-library", "Back to library", "ui-pdf"),
    entry(
        "ui-pdf-back-library-hint",
        "Goes back to the library.",
        "ui-pdf",
    ),
    entry("ui-pdf-zoom-label", "Zoom: { $zoom }", "ui-pdf"),
    entry("ui-pdf-zoom-in", "Zoom in", "ui-pdf"),
    entry("ui-pdf-zoom-in-hint", "Makes the page larger.", "ui-pdf"),
    entry("ui-pdf-zoom-out", "Zoom out", "ui-pdf"),
    entry("ui-pdf-zoom-out-hint", "Makes the page smaller.", "ui-pdf"),
    entry("ui-pdf-prev-hit", "Previous hit", "ui-pdf"),
    entry(
        "ui-pdf-prev-hit-hint",
        "Goes to the previous match.",
        "ui-pdf",
    ),
    entry("ui-pdf-next-hit", "Next hit", "ui-pdf"),
    entry("ui-pdf-next-hit-hint", "Goes to the next match.", "ui-pdf"),
    entry("ui-pdf-arrange-open", "Arrange pages ...", "ui-pdf"),
    entry(
        "ui-pdf-arrange-open-hint",
        "Opens the page arranger to reorder or remove pages.",
        "ui-pdf",
    ),
];
