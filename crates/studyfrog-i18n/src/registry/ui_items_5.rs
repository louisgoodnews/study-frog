//! The `ui-items` entries of the key registry, part 5 (EPIC-087). Generated from `locales/en`.

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-items` area, part 5.
pub(super) const PART_5: &[KeyEntry] = &[
    entry(
        "ui-items-props-parent-move-hint",
        "Moves this item under this stack.",
        "ui-items",
    ),
    entry(
        "ui-items-props-parent-none",
        "None (standalone)",
        "ui-items",
    ),
    entry(
        "ui-items-props-parent-none-hint",
        "Keeps this item without a stack.",
        "ui-items",
    ),
    entry("ui-items-props-priority-label", "Priority", "ui-items"),
    entry("ui-items-props-source", "Source: { $source }", "ui-items"),
    entry("ui-items-props-status-label", "Status", "ui-items"),
    entry("ui-items-props-subject-a11y", "Subject", "ui-items"),
    entry(
        "ui-items-props-subject-taught-by",
        "{ $name }, taught by { $teacher }",
        "ui-items",
    ),
    entry(
        "ui-items-props-subjects-empty",
        "Add subjects in Settings.",
        "ui-items",
    ),
    entry(
        "ui-items-props-subjects-from-stack",
        "Subjects (from the stack)",
        "ui-items",
    ),
    entry("ui-items-props-subjects-label", "Subjects", "ui-items"),
    entry(
        "ui-items-props-tags-label",
        "Tags (comma separated)",
        "ui-items",
    ),
    entry("ui-items-props-updated", "Updated { $date }", "ui-items"),
    entry("ui-items-relations-linked-from", "Linked from", "ui-items"),
    entry(
        "ui-items-relations-linked-from-empty",
        "Nothing links here yet.",
        "ui-items",
    ),
    entry("ui-items-relations-links-to", "Links to", "ui-items"),
    entry(
        "ui-items-relations-links-to-empty",
        "No links yet. Write [[Title]] to link a note.",
        "ui-items",
    ),
    entry(
        "ui-items-relations-open-link-hint",
        "Opens this link.",
        "ui-items",
    ),
    entry(
        "ui-items-relations-open-linked-hint",
        "Opens this linked item.",
        "ui-items",
    ),
    entry(
        "ui-items-reports-cmrr",
        "Workload against desired retention",
        "ui-items",
    ),
    entry(
        "ui-items-reports-empty",
        "No report for this stack yet.",
        "ui-items",
    ),
    entry(
        "ui-items-reports-least-heading",
        "The items this stack knows least:",
        "ui-items",
    ),
    entry(
        "ui-items-reports-loading",
        "Computing the reports…",
        "ui-items",
    ),
    entry("ui-items-reports-no-history", "no history yet", "ui-items"),
    entry(
        "ui-items-reports-no-item-history",
        "No item has a history yet.",
        "ui-items",
    ),
    entry("ui-items-reports-open-all", "Open all reports", "ui-items"),
    entry(
        "ui-items-reports-open-all-hint",
        "Opens every report.",
        "ui-items",
    ),
    entry(
        "ui-items-reports-stack-familiarity",
        "{ $name }: { $value } ({ $items } item(s))",
        "ui-items",
    ),
    entry(
        "ui-items-roadmap-describe",
        "{ $kind } { $title }, { $status }, { $from } to { $to }",
        "ui-items",
    ),
    entry(
        "ui-items-roadmap-empty",
        "Nothing to show yet: the roadmap lists the stacks inside this one and its items.",
        "ui-items",
    ),
];
