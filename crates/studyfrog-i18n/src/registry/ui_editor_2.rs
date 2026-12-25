//! The `ui-editor` entries of the key registry, part 2 (EPIC-087). Generated from `locales/en`.

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-editor` area (part 2).
pub const ENTRIES: &[KeyEntry] = &[
    entry(
        "ui-editor-graph-stats",
        "{ $items } items, { $links } links",
        "ui-editor",
    ),
    entry("ui-editor-graph-rerun", "Re-run layout", "ui-editor"),
    entry(
        "ui-editor-graph-rerun-hint",
        "Lays out the page again.",
        "ui-editor",
    ),
    entry(
        "ui-editor-graph-help",
        "Drag to pan, scroll to zoom, click an item to open it.",
        "ui-editor",
    ),
    entry(
        "ui-editor-graph-empty",
        "There are no items yet.",
        "ui-editor",
    ),
    entry(
        "ui-editor-graph-hover",
        "Pointing at: { $title }",
        "ui-editor",
    ),
    entry("ui-editor-graph-title", "Link graph", "ui-editor"),
    entry(
        "ui-editor-graph-list-heading",
        "Items as a list",
        "ui-editor",
    ),
    entry("ui-editor-graph-open-hint", "Opens this item.", "ui-editor"),
    entry(
        "ui-editor-graph-more",
        "… and { $count } more (use the graph or the stack browser)",
        "ui-editor",
    ),
    entry(
        "ui-editor-choice-type-open-hint",
        "Removes the option lines and makes this an open-text question, after a confirmation.",
        "ui-editor",
    ),
    entry(
        "ui-editor-choice-type-valid-hint",
        "Changes the answer type. The options already agree with it.",
        "ui-editor",
    ),
    entry(
        "ui-editor-choice-type-invalid-hint",
        "The options do not agree with this type yet; the change is refused until they do.",
        "ui-editor",
    ),
    entry(
        "ui-editor-choice-open-confirm-prompt",
        "Removing the option lines makes this an open-text question. Continue?",
        "ui-editor",
    ),
    entry(
        "ui-editor-choice-open-confirm",
        "Make open text",
        "ui-editor",
    ),
    entry(
        "ui-editor-choice-open-confirm-hint",
        "Removes the option lines and keeps the prompt.",
        "ui-editor",
    ),
    entry("ui-editor-choice-open-keep", "Keep options", "ui-editor"),
    entry(
        "ui-editor-choice-open-keep-hint",
        "Keeps the options as they are.",
        "ui-editor",
    ),
    entry("ui-editor-choice-option-hint", "Option text", "ui-editor"),
    entry("ui-editor-choice-option-correct", "Correct", "ui-editor"),
    entry(
        "ui-editor-choice-option-correct-hint",
        "Counts as a correct answer. Click to mark it wrong.",
        "ui-editor",
    ),
    entry("ui-editor-choice-option-wrong", "Wrong", "ui-editor"),
    entry(
        "ui-editor-choice-option-wrong-hint",
        "Counts as a wrong answer. Click to mark it correct.",
        "ui-editor",
    ),
    entry("ui-editor-choice-option-remove", "Remove", "ui-editor"),
    entry(
        "ui-editor-choice-option-remove-hint",
        "Removes this option from the item.",
        "ui-editor",
    ),
    entry(
        "ui-editor-choice-option-placeholder",
        "Option { $number }",
        "ui-editor",
    ),
    entry("ui-editor-choice-options-heading", "Options", "ui-editor"),
    entry(
        "ui-editor-choice-hint-single",
        "exactly one option must be correct",
        "ui-editor",
    ),
    entry(
        "ui-editor-choice-hint-multiple",
        "two or more options must be correct",
        "ui-editor",
    ),
    entry(
        "ui-editor-choice-type-mismatch",
        "The options do not match the answer type: { $hint }.",
        "ui-editor",
    ),
    entry("ui-editor-choice-add-option", "Add option", "ui-editor"),
    entry(
        "ui-editor-choice-add-option-hint",
        "Adds an empty wrong option at the end.",
        "ui-editor",
    ),
];
