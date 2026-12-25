//! The `ui-items` entries of the key registry, part 1 (EPIC-087). Generated from `locales/en`.

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-items` area, part 1.
pub(super) const PART_1: &[KeyEntry] = &[
    entry(
        "ui-items-achievements-badge",
        "{ $done } / { $total } achievements unlocked",
        "ui-items",
    ),
    entry(
        "ui-items-achievements-badge-hint",
        "Show this stack's achievements",
        "ui-items",
    ),
    entry("ui-items-add-extension", "Add from extension…", "ui-items"),
    entry(
        "ui-items-add-extension-hint",
        "Adds cards from a card type or importer that an extension provides.",
        "ui-items",
    ),
    entry("ui-items-backlog-column-empty", "Nothing here.", "ui-items"),
    entry("ui-items-backlog-counts-empty", "empty", "ui-items"),
    entry(
        "ui-items-backlog-intro",
        "Drag an item between the lists, or use its button. Up next makes an item Learning; Not yet planned puts it on hold.",
        "ui-items",
    ),
    entry(
        "ui-items-backlog-move-hint",
        "Moves this item in the study queue.",
        "ui-items",
    ),
    entry(
        "ui-items-backlog-move-not-planned",
        "Move { $title } to Not yet planned",
        "ui-items",
    ),
    entry(
        "ui-items-backlog-move-up-next",
        "Move { $title } to Up next",
        "ui-items",
    ),
    entry(
        "ui-items-backlog-not-planned",
        "Not yet planned",
        "ui-items",
    ),
    entry("ui-items-backlog-up-next", "Up next", "ui-items"),
    entry(
        "ui-items-board-intro",
        "Drag an item to another column, or use its Move menu.",
        "ui-items",
    ),
    entry("ui-items-board-move", "Move { $title }", "ui-items"),
    entry("ui-items-board-move-hint", "Moves this item.", "ui-items"),
    entry(
        "ui-items-board-move-status-hint",
        "Moves this item to this status.",
        "ui-items",
    ),
    entry("ui-items-child-stacks", "Stacks inside:", "ui-items"),
    entry(
        "ui-items-color-hex-a11y",
        "Custom color (#RRGGBB)",
        "ui-items",
    ),
    entry("ui-items-color-hex-hint", "#RRGGBB", "ui-items"),
    entry("ui-items-color-label", "Color", "ui-items"),
    entry("ui-items-color-none", "None", "ui-items"),
    entry("ui-items-color-none-a11y", "Color: none", "ui-items"),
    entry("ui-items-color-pick-a11y", "Pick a color", "ui-items"),
    entry(
        "ui-items-color-swatch-a11y",
        "Color: { $color }",
        "ui-items",
    ),
    entry("ui-items-comments-add", "Add", "ui-items"),
    entry(
        "ui-items-comments-add-hint",
        "Adds this comment.",
        "ui-items",
    ),
    entry("ui-items-comments-delete", "Delete", "ui-items"),
    entry(
        "ui-items-comments-delete-hint",
        "Delete comment",
        "ui-items",
    ),
    entry(
        "ui-items-comments-empty",
        "No comments on this item yet.",
        "ui-items",
    ),
    entry("ui-items-comments-heading", "Comments", "ui-items"),
];
