//! The `ui-items` entries of the key registry, part 4 (EPIC-087). Generated from `locales/en`.

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-items` area, part 4.
pub(super) const PART_4: &[KeyEntry] = &[
    entry(
        "ui-items-more-options-hint",
        "Shows more options.",
        "ui-items",
    ),
    entry(
        "ui-items-more-pres-hint",
        "How this deck is presented. You choose it; the app does not.",
        "ui-items",
    ),
    entry(
        "ui-items-more-pres-text-diagram",
        "Text with a diagram",
        "ui-items",
    ),
    entry(
        "ui-items-more-pres-text-diagram-hint",
        "Saved for this deck. The cards do not show a diagram yet.",
        "ui-items",
    ),
    entry("ui-items-more-pres-text-first", "Text first", "ui-items"),
    entry(
        "ui-items-more-pres-text-first-hint",
        "Cards show their text (the default).",
        "ui-items",
    ),
    entry("ui-items-more-presentation", "Presentation", "ui-items"),
    entry(
        "ui-items-more-select-all",
        "Select all items (bulk edit)",
        "ui-items",
    ),
    entry(
        "ui-items-more-select-all-hint",
        "Selects every item in the list for a bulk edit.",
        "ui-items",
    ),
    entry("ui-items-more-unmark", "Make normal folder…", "ui-items"),
    entry(
        "ui-items-more-unmark-hint",
        "Turns this stack back into a normal folder.",
        "ui-items",
    ),
    entry("ui-items-open-item", "Open { $title }", "ui-items"),
    entry("ui-items-open-item-hint", "Opens this item.", "ui-items"),
    entry(
        "ui-items-open-substack-hint",
        "Opens this sub-stack.",
        "ui-items",
    ),
    entry("ui-items-props-created", "Created { $date }", "ui-items"),
    entry("ui-items-props-difficulty-label", "Difficulty", "ui-items"),
    entry("ui-items-props-inherit", "inherit", "ui-items"),
    entry("ui-items-props-key-label", "Key", "ui-items"),
    entry(
        "ui-items-props-key-none",
        "none yet (Library: Assign keys)",
        "ui-items",
    ),
    entry("ui-items-props-kind-card", "card", "ui-items"),
    entry("ui-items-props-kind-diary", "diary", "ui-items"),
    entry("ui-items-props-kind-label", "Kind", "ui-items"),
    entry("ui-items-props-kind-note", "note", "ui-items"),
    entry("ui-items-props-kind-question", "question", "ui-items"),
    entry("ui-items-props-kind-stack", "stack", "ui-items"),
    entry(
        "ui-items-props-open-source",
        "Open source ({ $path })",
        "ui-items",
    ),
    entry(
        "ui-items-props-open-source-hint",
        "Opens the source file at this page.",
        "ui-items",
    ),
    entry(
        "ui-items-props-open-source-page",
        "Open source ({ $path }, page { $page })",
        "ui-items",
    ),
    entry(
        "ui-items-props-parent-a11y",
        "Parent stack: { $current }",
        "ui-items",
    ),
    entry("ui-items-props-parent-label", "Parent stack", "ui-items"),
];
