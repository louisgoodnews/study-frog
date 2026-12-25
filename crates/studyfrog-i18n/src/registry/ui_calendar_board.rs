//! The `ui-calendar` board entries of the key registry (EPIC-087). Generated from `locales/en`.

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-calendar` board area.
pub const ENTRIES: &[KeyEntry] = &[
    entry("calendar-board-heading", "Board", "calendar"),
    entry("calendar-board-loading", "Loading the board…", "calendar"),
    entry("calendar-board-over-wip", "Over the WIP limit", "calendar"),
    entry("calendar-board-points", "{ $points } pts", "calendar"),
    entry(
        "calendar-board-allow-wip",
        "Allow exceeding WIP limits",
        "calendar",
    ),
    entry("calendar-board-new-title", "New card title", "calendar"),
    entry(
        "calendar-board-new-title-hint",
        "added to the first column",
        "calendar",
    ),
    entry("calendar-board-add-card", "Add card", "calendar"),
    entry("calendar-board-add-card-hint", "Adds a card.", "calendar"),
    entry("calendar-board-pull", "Pull { $title }", "calendar"),
    entry(
        "calendar-board-pull-hint",
        "Moves the card to the previous column.",
        "calendar",
    ),
    entry("calendar-board-push", "Push { $title }", "calendar"),
    entry(
        "calendar-board-push-hint",
        "Moves the card to the next column.",
        "calendar",
    ),
    entry("calendar-board-move-up", "Move { $title } up", "calendar"),
    entry(
        "calendar-board-move-up-hint",
        "Moves the card one place up.",
        "calendar",
    ),
    entry(
        "calendar-board-move-down",
        "Move { $title } down",
        "calendar",
    ),
    entry(
        "calendar-board-move-down-hint",
        "Moves the card one place down.",
        "calendar",
    ),
    entry("calendar-board-edit", "Edit { $title }", "calendar"),
    entry(
        "calendar-board-edit-hint",
        "Opens this card for editing.",
        "calendar",
    ),
    entry("calendar-board-delete", "Delete { $title }", "calendar"),
    entry(
        "calendar-board-delete-hint",
        "Deletes this card from the board.",
        "calendar",
    ),
    entry("calendar-board-edit-card", "Edit card", "calendar"),
    entry("calendar-board-card-title", "Card title", "calendar"),
    entry("calendar-board-card-notes", "Card notes", "calendar"),
    entry(
        "calendar-board-estimate-points",
        "Estimate (points)",
        "calendar",
    ),
    entry("calendar-board-save-card", "Save card", "calendar"),
    entry(
        "calendar-board-save-card-hint",
        "Saves this card.",
        "calendar",
    ),
    entry("calendar-board-close-card", "Close card", "calendar"),
    entry(
        "calendar-board-close-card-hint",
        "Closes this card.",
        "calendar",
    ),
    entry("calendar-board-no-stack", "No stack", "calendar"),
    entry("calendar-board-linked-stack", "Linked stack", "calendar"),
];
