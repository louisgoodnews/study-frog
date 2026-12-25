//! The `ui-folders` entries of the key registry, part 6 (EPIC-087). Generated from `locales/en`.

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-folders` area, part 6.
pub const PART_6: &[KeyEntry] = &[
    entry("library-bulk-add-tag", "Add tag", "ui-folders"),
    entry(
        "library-bulk-add-tag-hint",
        "Adds a tag to the item.",
        "ui-folders",
    ),
    entry("library-bulk-remove-tag", "Remove tag", "ui-folders"),
    entry(
        "library-bulk-remove-tag-hint",
        "Removes this tag from the item.",
        "ui-folders",
    ),
    entry(
        "library-bulk-delete-hint",
        "Deletes the selected items after you confirm.",
        "ui-folders",
    ),
    entry("library-bulk-delete-ask", "{ $n ->", "ui-folders"),
    entry("library-bulk-delete-yes", "Yes, delete", "ui-folders"),
    entry(
        "library-bulk-delete-yes-hint",
        "Deletes it for good.",
        "ui-folders",
    ),
    entry("library-bulk-delete-keep", "Keep them", "ui-folders"),
    entry(
        "library-bulk-delete-keep-hint",
        "Keeps the items that were already there.",
        "ui-folders",
    ),
    entry(
        "library-keys-missing-hint",
        "{ $count } stacks and items have no key (such as FLASHCARD_12) yet",
        "ui-folders",
    ),
    entry("library-keys-assign-ellipsis", "Assign keys…", "ui-folders"),
    entry(
        "library-keys-confirm-ask",
        "Give the { $count } stacks and items without a key their key (STACK_1, FLASHCARD_1, NOTE_1, QUESTION_1, ...)? A `key:` line is added to each file; Undo takes it back.",
        "ui-folders",
    ),
    entry("library-keys-assign", "Assign keys", "ui-folders"),
    entry(
        "library-keys-assign-hint",
        "Gives every item without a key a key.",
        "ui-folders",
    ),
    entry("library-pdfs-unreadable", "cannot be read", "ui-folders"),
    entry("library-pdfs-pages", "{ $n ->", "ui-folders"),
    entry("library-pdfs-new-name", "New file name", "ui-folders"),
    entry("library-pdfs-pill", "pdf", "ui-folders"),
    entry("library-pdfs-heading", "PDF files", "ui-folders"),
    entry("library-pdfs-add", "Add PDF ...", "ui-folders"),
    entry(
        "library-pdfs-add-hint",
        "Adds a PDF file to this stack.",
        "ui-folders",
    ),
    entry(
        "library-pdfs-empty",
        "No PDF files in this stack yet.",
        "ui-folders",
    ),
    entry("library-search-query-label", "Query text", "ui-folders"),
    entry(
        "library-search-query-hint",
        "status = new AND due <= 7d ORDER BY due",
        "ui-folders",
    ),
    entry(
        "library-search-error-col",
        "Column { $column }: { $message }",
        "ui-folders",
    ),
    entry("library-search-insert", "Insert { $text }", "ui-folders"),
    entry(
        "library-search-insert-hint",
        "Puts this into the text at the cursor.",
        "ui-folders",
    ),
    entry("library-search-mode-standard", "Standard", "ui-folders"),
    entry("library-search-mode-query", "Query", "ui-folders"),
    entry(
        "library-table-sort-hint",
        "Sorts the list by this column.",
        "ui-folders",
    ),
    entry(
        "library-table-sort-a11y",
        "Sort by { $column }",
        "ui-folders",
    ),
    entry(
        "library-table-sort-asc-a11y",
        "Sort by { $column }, sorted ascending",
        "ui-folders",
    ),
    entry(
        "library-table-sort-desc-a11y",
        "Sort by { $column }, sorted descending",
        "ui-folders",
    ),
];
