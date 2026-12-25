//! Part 06 of the `ui-modals` entries of the key registry (EPIC-087).

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-modals` area (part 06).
pub(super) const ENTRIES: &[KeyEntry] = &[
    entry("ui-modals-import-card-type", "Card type:", "ui-modals"),
    entry("ui-modals-import-cards", "Import cards", "ui-modals"),
    entry(
        "ui-modals-import-cards-hint",
        "Imports the cards from the file.",
        "ui-modals",
    ),
    entry("ui-modals-import-file", "File to import", "ui-modals"),
    entry(
        "ui-modals-import-file-hint",
        "/path/to/cards.csv or .tsv",
        "ui-modals",
    ),
    entry("ui-modals-import-from-file", "From a file", "ui-modals"),
    entry(
        "ui-modals-import-from-type",
        "From a card type",
        "ui-modals",
    ),
    entry(
        "ui-modals-import-heading",
        "Import into { $target }",
        "ui-modals",
    ),
    entry("ui-modals-import-into", "Import into", "ui-modals"),
    entry("ui-modals-import-new-stack", "New stack…", "ui-modals"),
    entry(
        "ui-modals-import-new-stack-hint",
        "e.g. Spanish/verbs",
        "ui-modals",
    ),
    entry(
        "ui-modals-import-new-stack-name",
        "New stack name",
        "ui-modals",
    ),
    entry(
        "ui-modals-import-none",
        "Nothing to import with yet: importers and card types come from extensions. Cards, notes and questions are made with Create.",
        "ui-modals",
    ),
    entry(
        "ui-modals-import-path",
        "File or folder to import",
        "ui-modals",
    ),
    entry("ui-modals-import-path-hint", "/path/to/file", "ui-modals"),
    entry("ui-modals-import-reads", "Reads: { $kinds }", "ui-modals"),
    entry("ui-modals-import-source-text", "Source text", "ui-modals"),
    entry(
        "ui-modals-import-vault-root",
        "Vault root (no stack)",
        "ui-modals",
    ),
    entry("ui-modals-kind-card", "Card", "ui-modals"),
    entry("ui-modals-kind-note", "Note", "ui-modals"),
    entry("ui-modals-kind-question", "Question", "ui-modals"),
    entry("ui-modals-kind-stack", "Stack", "ui-modals"),
    entry(
        "ui-modals-mock-cancel-hint",
        "Close without generating an exam.",
        "ui-modals",
    ),
    entry("ui-modals-mock-confirm", "Generate exam", "ui-modals"),
    entry(
        "ui-modals-mock-confirm-hint",
        "Generate the mock exam with the selected item formats.",
        "ui-modals",
    ),
    entry("ui-modals-mock-dec-sym", "-", "ui-modals"),
    entry(
        "ui-modals-mock-dec-total-a11y",
        "Decrease total questions",
        "ui-modals",
    ),
    entry(
        "ui-modals-mock-dec-total-hint",
        "Decrease total questions by 1.",
        "ui-modals",
    ),
    entry(
        "ui-modals-mock-dec-val-a11y",
        "Decrease { $format }",
        "ui-modals",
    ),
    entry(
        "ui-modals-mock-dec-val-hint",
        "Decrease { $format } value.",
        "ui-modals",
    ),
];
