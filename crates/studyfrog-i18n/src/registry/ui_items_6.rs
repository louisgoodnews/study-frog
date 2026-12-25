//! The `ui-items` entries of the key registry, part 6 (EPIC-087). Generated from `locales/en`.

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-items` area, part 6.
pub(super) const PART_6: &[KeyEntry] = &[
    entry("ui-items-roadmap-kind-item", "Item", "ui-items"),
    entry("ui-items-roadmap-kind-stack", "Stack", "ui-items"),
    entry("ui-items-roadmap-today", "Today", "ui-items"),
    entry("ui-items-roadmap-zoom", "Zoom", "ui-items"),
    entry("ui-items-schedule-clear", "Clear due date", "ui-items"),
    entry(
        "ui-items-schedule-clear-hint",
        "Removes the due date.",
        "ui-items",
    ),
    entry(
        "ui-items-schedule-current-due",
        "Current due date:",
        "ui-items",
    ),
    entry("ui-items-schedule-due-date", "Due date", "ui-items"),
    entry(
        "ui-items-schedule-due-days",
        "Due in { $days } days",
        "ui-items",
    ),
    entry("ui-items-schedule-due-one", "Due in 1 day", "ui-items"),
    entry("ui-items-schedule-due-today", "Due today", "ui-items"),
    entry("ui-items-schedule-none", "No due date set", "ui-items"),
    entry(
        "ui-items-schedule-overdue-days",
        "Overdue by { $days } days",
        "ui-items",
    ),
    entry(
        "ui-items-schedule-overdue-one",
        "Overdue by 1 day",
        "ui-items",
    ),
    entry("ui-items-schedule-remind-me", "Remind me:", "ui-items"),
    entry(
        "ui-items-schedule-set-week",
        "Set due in 1 week",
        "ui-items",
    ),
    entry(
        "ui-items-schedule-set-week-hint",
        "Sets the due date to one week from today.",
        "ui-items",
    ),
    entry(
        "ui-items-stacks-add-a11y",
        "Add to stack { $title }",
        "ui-items",
    ),
    entry(
        "ui-items-stacks-add-item-hint",
        "Adds this item to this stack.",
        "ui-items",
    ),
    entry("ui-items-stacks-add-menu", "Add to stack…", "ui-items"),
    entry(
        "ui-items-stacks-add-menu-hint",
        "Adds this to a stack you choose.",
        "ui-items",
    ),
    entry("ui-items-stacks-days", "{ $days } d", "ui-items"),
    entry("ui-items-stacks-heading", "Stacks & references", "ui-items"),
    entry(
        "ui-items-stacks-metrics",
        "Schedule: { $schedule } • Due: { $due } • Familiarity: { $familiarity }",
        "ui-items",
    ),
    entry(
        "ui-items-stacks-no-refs",
        "Not referenced by other stacks yet.",
        "ui-items",
    ),
    entry("ui-items-stacks-primary", "primary", "ui-items"),
    entry("ui-items-stacks-referenced", "referenced", "ui-items"),
    entry("ui-items-stacks-remove", "Remove", "ui-items"),
    entry(
        "ui-items-stacks-remove-a11y",
        "Remove from { $title }",
        "ui-items",
    ),
    entry(
        "ui-items-stacks-remove-hint",
        "Removes this item from the stack; the item itself is kept.",
        "ui-items",
    ),
];
