//! The `ui-folders` entries of the key registry, part 4 (EPIC-087). Generated from `locales/en`.

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-folders` area, part 4.
pub const PART_4: &[KeyEntry] = &[
    entry("folders-menu-open-hint", "Opens this file.", "ui-folders"),
    entry("folders-menu-open-file-a11y", "Open file", "ui-folders"),
    entry("folders-menu-rename-file-a11y", "Rename file", "ui-folders"),
    entry("folders-menu-move-file-a11y", "Move file to", "ui-folders"),
    entry("folders-menu-delete-file-a11y", "Delete file", "ui-folders"),
    entry(
        "folders-tree-toggle-hint",
        "Opens or closes this folder.",
        "ui-folders",
    ),
    entry("folders-tree-toggle-a11y", "Toggle { $name }", "ui-folders"),
    entry("folders-badge-stack", "[S]", "ui-folders"),
    entry("folders-badge-folder", "[F]", "ui-folders"),
    entry("folders-badge-pdf", "[PDF]", "ui-folders"),
    entry("folders-badge-image", "[IMG]", "ui-folders"),
    entry("folders-badge-other", "[{ $ext }]", "ui-folders"),
    entry("folders-tree-rename-a11y", "Rename { $name }", "ui-folders"),
    entry(
        "library-cards-scheduler-default",
        "{ $name } (default)",
        "ui-folders",
    ),
    entry(
        "library-cards-inside-other",
        "inside another stack",
        "ui-folders",
    ),
    entry("library-cards-in-place", "in { $place }", "ui-folders"),
    entry("library-cards-count-cards", "{ $n } cards", "ui-folders"),
    entry("library-cards-count-notes", "{ $n } notes", "ui-folders"),
    entry(
        "library-cards-count-questions",
        "{ $n } questions",
        "ui-folders",
    ),
    entry("library-cards-empty", "empty", "ui-folders"),
    entry(
        "library-cards-limits",
        "{ $scheduler } · { $new } new / { $review } reviews a day",
        "ui-folders",
    ),
    entry("library-list-stacks", "STACKS", "ui-folders"),
    entry("library-list-inbox", "Inbox ({ $count })", "ui-folders"),
    entry("library-list-all-items", "All items", "ui-folders"),
    entry("library-list-overview", "Overview", "ui-folders"),
    entry("library-list-new-stack", "New stack…", "ui-folders"),
    entry(
        "library-list-new-stack-hint",
        "Makes a new stack and puts the items in it.",
        "ui-folders",
    ),
    entry("library-overview-title", "All stacks", "ui-folders"),
    entry(
        "library-overview-counts",
        "{ $stacks } stacks, { $items } items",
        "ui-folders",
    ),
    entry(
        "library-overview-empty",
        "No stacks yet. Use Create, or add a folder with a _stack.md file to the vault.",
        "ui-folders",
    ),
    entry(
        "library-overview-inbox",
        "Inbox: { $count } items outside any stack",
        "ui-folders",
    ),
    entry(
        "library-overview-problems",
        "Problems ({ $count })",
        "ui-folders",
    ),
    entry("library-bulk-filters", "Filters", "ui-folders"),
    entry(
        "library-bulk-no-filters",
        "No saved filters yet.",
        "ui-folders",
    ),
];
