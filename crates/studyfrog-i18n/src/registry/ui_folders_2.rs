//! The `ui-folders` entries of the key registry, part 2 (EPIC-087). Generated from `locales/en`.

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-folders` area, part 2.
pub const PART_2: &[KeyEntry] = &[
    entry(
        "folders-list-empty",
        "No entries to show in this folder.",
        "ui-folders",
    ),
    entry("folders-col-name", "Name", "ui-folders"),
    entry("folders-col-type", "Type", "ui-folders"),
    entry("folders-col-size", "Size", "ui-folders"),
    entry("folders-col-modified", "Modified", "ui-folders"),
    entry("folders-sort-by-hint", "Sort by { $column }.", "ui-folders"),
    entry("folders-sort-by-a11y", "Sort by { $column }", "ui-folders"),
    entry("folders-item-count", "{ $n ->", "ui-folders"),
    entry(
        "folders-star-hint",
        "Star or unstar this item.",
        "ui-folders",
    ),
    entry("folders-star-a11y", "Star { $name }", "ui-folders"),
    entry(
        "folders-nav-back-hint",
        "Go back to previous folder.",
        "ui-folders",
    ),
    entry("folders-nav-back-a11y", "Folder back", "ui-folders"),
    entry(
        "folders-nav-forward-hint",
        "Go forward to next folder.",
        "ui-folders",
    ),
    entry("folders-nav-forward-a11y", "Folder forward", "ui-folders"),
    entry(
        "folders-nav-up-hint",
        "Go up to parent folder.",
        "ui-folders",
    ),
    entry("folders-nav-up-a11y", "Folder up", "ui-folders"),
    entry(
        "folders-breadcrumb-root-hint",
        "Go to vault root.",
        "ui-folders",
    ),
    entry("folders-breadcrumb-a11y", "Path { $name }", "ui-folders"),
    entry("folders-view-grid", "Grid", "ui-folders"),
    entry("folders-view-grid-a11y", "Grid view", "ui-folders"),
    entry("folders-view-list", "List", "ui-folders"),
    entry("folders-view-list-a11y", "List view", "ui-folders"),
    entry("folders-view-tree", "Tree", "ui-folders"),
    entry("folders-view-tree-a11y", "Tree view", "ui-folders"),
    entry(
        "folders-view-switch-hint",
        "Switch to { $view }.",
        "ui-folders",
    ),
    entry("folders-sort-order-a11y", "Sort order", "ui-folders"),
    entry("folders-sort-name-asc", "Name (A to Z)", "ui-folders"),
    entry("folders-sort-name-desc", "Name (Z to A)", "ui-folders"),
    entry("folders-sort-mtime-desc", "Modified (newest)", "ui-folders"),
    entry("folders-sort-mtime-asc", "Modified (oldest)", "ui-folders"),
    entry("folders-sort-kind-asc", "Type (A to Z)", "ui-folders"),
    entry("folders-sort-kind-desc", "Type (Z to A)", "ui-folders"),
    entry("folders-sort-size-desc", "Size (largest)", "ui-folders"),
    entry("folders-sort-size-asc", "Size (smallest)", "ui-folders"),
];
