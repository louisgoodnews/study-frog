//! Indirect and plural UI registry entries, part 6 (EPIC-087).

use super::KeyEntry;
use crate::registry::entry;

/// Registry entries of indirect and plural UI strings, part 6.
pub const ENTRIES: &[KeyEntry] = &[
    entry("ui-pdf-arrange-saved-skipped", "{ $n ->", "ui-pdf"),
    entry(
        "ui-pdf-pictures-none",
        "This page has no pictures to save.",
        "ui-pdf",
    ),
    entry("ui-pdf-pictures-saved", "{ $n ->", "ui-pdf"),
    entry(
        "ui-pdf-pictures-save-failed",
        "Could not save the pictures: { $error }",
        "ui-pdf",
    ),
    entry(
        "ui-pdf-snapshot-saved",
        "Saved the snapshot as { $path }.",
        "ui-pdf",
    ),
    entry(
        "ui-pdf-snapshot-save-failed",
        "Could not save the snapshot: { $error }",
        "ui-pdf",
    ),
    entry("ui-pdf-library-renamed", "{ $n ->", "ui-pdf"),
    entry(
        "ui-pdf-library-list-failed",
        "Could not list the PDFs: { $error }",
        "ui-pdf",
    ),
    entry(
        "ui-pdf-library-need-stack",
        "Open a stack first, then add the PDF to it.",
        "ui-pdf",
    ),
    entry(
        "ui-pdf-library-added",
        "Added { $path }. It is indexed in a moment.",
        "ui-pdf",
    ),
    entry(
        "ui-pdf-library-add-failed",
        "Could not add the PDF: { $error }",
        "ui-pdf",
    ),
    entry(
        "ui-pdf-library-rename-failed",
        "Could not rename: { $error }",
        "ui-pdf",
    ),
    entry(
        "ui-settings-reading-saved",
        "Reading speed saved: { $wpm } words per minute.",
        "ui-settings",
    ),
    entry(
        "ui-settings-reading-reset-done",
        "Reading speed reset to the default of { $wpm } words per minute.",
        "ui-settings",
    ),
    entry(
        "ui-agent-classroom-saved-missing",
        "That session is no longer saved.",
        "ui-agent",
    ),
    entry(
        "ui-agent-classroom-saved-need-vault",
        "Open a vault first.",
        "ui-agent",
    ),
    entry(
        "ui-agent-classroom-saved-exported",
        "Exported to { $path }",
        "ui-agent",
    ),
    entry(
        "ui-agent-classroom-saved-deleted",
        "Session deleted.",
        "ui-agent",
    ),
    entry(
        "ui-agent-local-model-name",
        "Local model (Ollama)",
        "ui-agent",
    ),
    entry(
        "reports-pacer-on-track",
        "On track: { $pct } % of the cards would be at 90 % recall on the day.",
        "ui-reports",
    ),
];
