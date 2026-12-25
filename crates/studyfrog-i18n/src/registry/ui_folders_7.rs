//! The `ui-folders` entries of the key registry, part 7 (EPIC-087). Generated from `locales/en`.

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-folders` area, part 7.
pub const PART_7: &[KeyEntry] = &[
    entry(
        "library-table-count-line",
        "{ $shown } of { $total } items",
        "ui-folders",
    ),
    entry("library-table-columns", "Columns", "ui-folders"),
    entry(
        "library-table-columns-hint",
        "Shows or hides the columns of the list.",
        "ui-folders",
    ),
    entry("library-table-empty", "No items here yet.", "ui-folders"),
    entry(
        "library-table-no-match",
        "No items match. Clear the search?",
        "ui-folders",
    ),
    entry("library-table-color-a11y", "Color { $color }", "ui-folders"),
    entry("library-table-open-hint", "Opens this item.", "ui-folders"),
    entry("library-table-inbox", "Inbox", "ui-folders"),
    entry("library-table-from", "(from { $from })", "ui-folders"),
    entry(
        "ui-folders-sort-column-hint",
        "Sorts this column.",
        "ui-folders",
    ),
    entry("folders-size-b", "{ $n } B", "ui-folders"),
    entry("folders-size-kb", "{ $n } KB", "ui-folders"),
    entry("folders-size-mb", "{ $n } MB", "ui-folders"),
    entry("folders-modified-recorded", "Recorded", "ui-folders"),
    entry("folders-modified-today", "Today", "ui-folders"),
    entry("folders-modified-yesterday", "Yesterday", "ui-folders"),
    entry("folders-modified-days-ago", "{ $n ->", "ui-folders"),
    entry(
        "folders-status-selected",
        "\"{ $name }\" selected ({ $detail })",
        "ui-folders",
    ),
    entry("folders-status-in-view", "{ $n ->", "ui-folders"),
    entry(
        "folders-grid-empty-starred",
        "No starred items yet.",
        "ui-folders",
    ),
    entry(
        "folders-grid-empty-filter",
        "No items match this filter.",
        "ui-folders",
    ),
    entry(
        "folders-grid-empty",
        "This folder is empty. Use + Folder or + Note to add something.",
        "ui-folders",
    ),
    entry("library-bulk-changed", "{ $n ->", "ui-folders"),
    entry("library-bulk-changed-skipped", "{ $n ->", "ui-folders"),
    entry(
        "library-bulk-skipped",
        "{ $count } left alone: { $first }",
        "ui-folders",
    ),
    entry(
        "library-bulk-change-error",
        "Could not change the items: { $error }",
        "ui-folders",
    ),
];
