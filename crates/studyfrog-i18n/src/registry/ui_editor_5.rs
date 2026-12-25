//! The `ui-editor` entries of the key registry, part 5 (EPIC-087). Generated from `locales/en`.

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-editor` area (part 5).
pub const ENTRIES: &[KeyEntry] = &[
    entry("ui-editor-learn-remove", "Remove", "ui-editor"),
    entry(
        "ui-editor-learn-remove-hint",
        "Removes this step, or this wire, from the mode.",
        "ui-editor",
    ),
    entry("ui-editor-learn-node-label-hint", "label", "ui-editor"),
    entry("ui-editor-learn-add-node", "Add node", "ui-editor"),
    entry(
        "ui-editor-learn-add-node-hint",
        "Adds a step of the chosen kind, labelled with the text typed (or its kind).",
        "ui-editor",
    ),
    entry(
        "ui-editor-learn-ready",
        "Ready to save: the mode can run.",
        "ui-editor",
    ),
    entry(
        "ui-editor-learn-before-save",
        "Before it can be saved:",
        "ui-editor",
    ),
    entry(
        "ui-editor-learn-report-heading",
        "Custom report",
        "ui-editor",
    ),
    entry("ui-editor-learn-report-show", "Show report", "ui-editor"),
    entry(
        "ui-editor-learn-report-show-hint",
        "Reads this mode's runs only. Built-in reports never include them; nothing is read until you press this.",
        "ui-editor",
    ),
    entry(
        "ui-editor-learn-report-visits",
        "Entries per step",
        "ui-editor",
    ),
    entry(
        "ui-editor-learn-report-ratings",
        "Ratings given",
        "ui-editor",
    ),
    entry(
        "ui-editor-learn-report-branches",
        "Branches taken",
        "ui-editor",
    ),
    entry("ui-editor-learn-report-run-one", "run", "ui-editor"),
    entry("ui-editor-learn-report-run-other", "runs", "ui-editor"),
    entry("ui-editor-learn-report-item-one", "item", "ui-editor"),
    entry("ui-editor-learn-report-item-other", "items", "ui-editor"),
    entry(
        "ui-editor-learn-report-summary",
        "{ $runs } { $run_noun } ({ $finished } finished), { $items } { $item_noun } reached.",
        "ui-editor",
    ),
    entry("ui-editor-learn-wires", "Wires", "ui-editor"),
    entry(
        "ui-editor-learn-wire-when",
        "when { $condition }",
        "ui-editor",
    ),
    entry("ui-editor-learn-wire-from", "from", "ui-editor"),
    entry("ui-editor-learn-wire-to", "to", "ui-editor"),
    entry("ui-editor-learn-wire-plain", "plain", "ui-editor"),
    entry("ui-editor-learn-add-wire", "Add wire", "ui-editor"),
    entry(
        "ui-editor-learn-add-wire-hint",
        "Adds a wire from the first step to the second, with the condition chosen (plain if none).",
        "ui-editor",
    ),
    entry("ui-editor-md-tool-bold", "B", "ui-editor"),
    entry("ui-editor-md-tool-bold-hint", "Bold", "ui-editor"),
    entry("ui-editor-md-tool-italic", "I", "ui-editor"),
    entry("ui-editor-md-tool-italic-hint", "Italic", "ui-editor"),
    entry("ui-editor-md-tool-underline", "U", "ui-editor"),
    entry("ui-editor-md-tool-underline-hint", "Underline", "ui-editor"),
    entry("ui-editor-md-tool-strike", "S", "ui-editor"),
];
