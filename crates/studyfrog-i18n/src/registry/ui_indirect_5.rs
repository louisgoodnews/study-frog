//! Indirect and plural UI registry entries, part 5 (EPIC-087).

use super::KeyEntry;
use crate::registry::entry;

/// Registry entries of indirect and plural UI strings, part 5.
pub const ENTRIES: &[KeyEntry] = &[
    entry(
        "games-mock-title-slide",
        "Mock exam from a lecture PDF",
        "ui-games",
    ),
    entry("ui-items-summary-total", "{ $n ->", "ui-items"),
    entry(
        "ui-items-summary-status-row",
        "{ $status }: { $count } ({ $share } %)",
        "ui-items",
    ),
    entry(
        "ui-modals-backup-failed",
        "The backup failed: { $error }",
        "ui-modals",
    ),
    entry(
        "ui-modals-backup-unusable",
        "That is not a usable backup: { $error }",
        "ui-modals",
    ),
    entry(
        "ui-modals-backup-restored",
        "Restored into { $folder }",
        "ui-modals",
    ),
    entry(
        "ui-modals-backup-restore-failed",
        "The restore failed: { $error }",
        "ui-modals",
    ),
    entry(
        "ui-modals-transfer-exported",
        "Exported to { $path }.",
        "ui-modals",
    ),
    entry(
        "ui-modals-transfer-export-failed",
        "Could not export: { $error }",
        "ui-modals",
    ),
    entry(
        "ui-modals-transfer-example-saved",
        "Saved the example to { $path }.",
        "ui-modals",
    ),
    entry(
        "ui-modals-transfer-example-failed",
        "Could not save the example: { $error }",
        "ui-modals",
    ),
    entry(
        "ui-modals-transfer-import-failed",
        "Could not import: { $error }",
        "ui-modals",
    ),
    entry("ui-pdf-find-hint", "Find in this PDF", "ui-pdf"),
    entry(
        "ui-pdf-find-tooltip",
        "Finds the text in this PDF.",
        "ui-pdf",
    ),
    entry(
        "ui-pdf-arrange-cell-base",
        "{ $pos }: page { $page }",
        "ui-pdf",
    ),
    entry(
        "ui-pdf-arrange-cell-file",
        "{ $pos }: page { $page } (file { $source })",
        "ui-pdf",
    ),
    entry(
        "ui-pdf-arrange-cell-turned",
        "{ $pos }: page { $page }, turned { $degrees }",
        "ui-pdf",
    ),
    entry(
        "ui-pdf-arrange-cell-file-turned",
        "{ $pos }: page { $page } (file { $source }), turned { $degrees }",
        "ui-pdf",
    ),
    entry("ui-pdf-notes-colour-a11y", "Colour { $name }", "ui-pdf"),
    entry("ui-pdf-arrange-saved", "{ $n ->", "ui-pdf"),
];
