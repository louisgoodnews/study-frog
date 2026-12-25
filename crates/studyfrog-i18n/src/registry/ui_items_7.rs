//! The `ui-items` entries of the key registry, part 7 (EPIC-087). Generated from `locales/en`.

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-items` area, part 7.
pub(super) const PART_7: &[KeyEntry] = &[
    entry("ui-items-summary-activity", "Activity", "ui-items"),
    entry(
        "ui-items-summary-familiarity",
        "familiarity { $percent } %",
        "ui-items",
    ),
    entry(
        "ui-items-summary-loading",
        "Reading the summary…",
        "ui-items",
    ),
    entry(
        "ui-items-summary-no-activity",
        "No activity yet",
        "ui-items",
    ),
    entry("ui-items-summary-no-history", "no history", "ui-items"),
    entry(
        "ui-items-summary-no-substacks",
        "No stacks inside this one.",
        "ui-items",
    ),
    entry("ui-items-summary-priorities", "Priorities", "ui-items"),
    entry(
        "ui-items-summary-status-overview",
        "Status overview",
        "ui-items",
    ),
    entry(
        "ui-items-summary-substack-line",
        "{ $status } - { $done } of { $total } done - { $familiarity }",
        "ui-items",
    ),
    entry("ui-items-summary-substacks", "Sub-stacks", "ui-items"),
    entry("ui-items-summary-types", "Types", "ui-items"),
    entry("ui-items-summary-what-created", "created", "ui-items"),
    entry("ui-items-summary-what-edited", "edited", "ui-items"),
    entry("ui-items-summary-what-rehearsed", "rehearsed", "ui-items"),
    entry("ui-items-tabbar-more", "More", "ui-items"),
    entry(
        "ui-items-tabbar-show-hint",
        "Shows this tab of the stack.",
        "ui-items",
    ),
    entry("ui-items-tree-due", "due { $date }", "ui-items"),
    entry(
        "ui-items-tree-empty",
        "No stacks inside this one. Create one with New item and choose Stack.",
        "ui-items",
    ),
    entry("ui-items-tree-fold", "Fold", "ui-items"),
    entry(
        "ui-items-tree-line",
        "{ $status } - { $done } of { $total } done - { $due } - { $familiarity }",
        "ui-items",
    ),
    entry(
        "ui-items-tree-loading",
        "Reading the sub-stacks…",
        "ui-items",
    ),
    entry("ui-items-tree-no-due", "no due date", "ui-items"),
    entry(
        "ui-items-tree-toggle-a11y",
        "{ $action } { $title }",
        "ui-items",
    ),
    entry(
        "ui-items-tree-toggle-hint",
        "Shows or hides the sub-stacks of this stack.",
        "ui-items",
    ),
    entry("ui-items-tree-unfold", "Unfold", "ui-items"),
];
