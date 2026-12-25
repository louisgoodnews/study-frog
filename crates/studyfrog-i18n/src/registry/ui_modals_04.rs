//! Part 04 of the `ui-modals` entries of the key registry (EPIC-087).

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-modals` area (part 04).
pub(super) const ENTRIES: &[KeyEntry] = &[
    entry(
        "ui-modals-edit-tags-hint",
        "comma, separated, tags",
        "ui-modals",
    ),
    entry("ui-modals-edit-title-hint", "give it a title", "ui-modals"),
    entry(
        "ui-modals-export-back-hint",
        "Goes back to the export options.",
        "ui-modals",
    ),
    entry("ui-modals-export-btn", "Export…", "ui-modals"),
    entry(
        "ui-modals-export-btn-hint",
        "Opens the export dialog: choose a format and where to write the file.",
        "ui-modals",
    ),
    entry(
        "ui-modals-export-choose-format",
        "Choose export format:",
        "ui-modals",
    ),
    entry("ui-modals-export-dest", "Write to folder", "ui-modals"),
    entry(
        "ui-modals-export-dest-hint",
        "/path/to/a/folder",
        "ui-modals",
    ),
    entry(
        "ui-modals-export-fmt-csv",
        "CSV (cards and questions)",
        "ui-modals",
    ),
    entry(
        "ui-modals-export-fmt-json",
        "JSON with pictures (zip)",
        "ui-modals",
    ),
    entry(
        "ui-modals-export-fmt-md",
        "Markdown files (zip)",
        "ui-modals",
    ),
    entry("ui-modals-export-fmt-ron", "RON", "ui-modals"),
    entry("ui-modals-export-fmt-toml", "TOML", "ui-modals"),
    entry("ui-modals-export-mode-advanced", "Advanced", "ui-modals"),
    entry(
        "ui-modals-export-mode-advanced-note",
        "Advanced includes scheduling: the review history and the schedule (JSON only).",
        "ui-modals",
    ),
    entry(
        "ui-modals-export-mode-default",
        "Default: without scheduling",
        "ui-modals",
    ),
    entry("ui-modals-export-mode-title", "Export mode", "ui-modals"),
    entry(
        "ui-modals-export-note-md",
        "Markdown files (import as an Obsidian vault or open directly).",
        "ui-modals",
    ),
    entry(
        "ui-modals-export-note-other",
        "Can be imported back into StudyFrog.",
        "ui-modals",
    ),
    entry("ui-modals-export-pdf-btn", "Export to PDF…", "ui-modals"),
    entry(
        "ui-modals-export-pdf-btn-hint",
        "Writes this as a PDF file you choose.",
        "ui-modals",
    ),
    entry("ui-modals-export-submit", "Export", "ui-modals"),
    entry(
        "ui-modals-export-submit-hint",
        "Writes the data to a file you choose.",
        "ui-modals",
    ),
    entry(
        "ui-modals-export-title",
        "Export Library or Stack",
        "ui-modals",
    ),
    entry("ui-modals-export-what", "Export what", "ui-modals"),
    entry("ui-modals-export-whole", "Whole library", "ui-modals"),
    entry(
        "ui-modals-fields-also-a11y",
        "Also in (optional)",
        "ui-modals",
    ),
    entry(
        "ui-modals-fields-also-in",
        "Also in: { $label }",
        "ui-modals",
    ),
    entry("ui-modals-fields-also-none", "Also in: none", "ui-modals"),
    entry(
        "ui-modals-fields-due-date",
        "Due date (optional)",
        "ui-modals",
    ),
];
