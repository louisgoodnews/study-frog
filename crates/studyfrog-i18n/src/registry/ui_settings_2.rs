//! Part 2 of the `ui-settings` entries of the key registry (EPIC-087). Generated from `locales/en`.

use crate::registry::{KeyEntry, entry};

/// Slice 2 of `ui-settings` registry entries.
pub(super) const ENTRIES: &[KeyEntry] = &[
    entry(
        "ui-settings-home-greeting-afternoon",
        "Good afternoon",
        "ui-settings",
    ),
    entry(
        "ui-settings-home-greeting-evening",
        "Good evening",
        "ui-settings",
    ),
    entry("ui-settings-home-ago-today", "today", "ui-settings"),
    entry("ui-settings-home-ago-yesterday", "yesterday", "ui-settings"),
    entry(
        "ui-settings-home-ago-days",
        "{ $days } days ago",
        "ui-settings",
    ),
    entry("ui-settings-home-overdue-today", "due today", "ui-settings"),
    entry(
        "ui-settings-home-overdue-one",
        "1 day overdue",
        "ui-settings",
    ),
    entry(
        "ui-settings-home-overdue-days",
        "{ $days } days overdue",
        "ui-settings",
    ),
    entry("ui-settings-home-title", "Home", "ui-settings"),
    entry(
        "ui-settings-home-loading",
        "Looking at what is ready…",
        "ui-settings",
    ),
    entry(
        "ui-settings-home-stacks-count",
        "{ $count } stacks",
        "ui-settings",
    ),
    entry("ui-settings-home-coming-up", "Coming up", "ui-settings"),
    entry("ui-settings-home-today", "Today", "ui-settings"),
    entry(
        "ui-settings-home-no-sessions",
        "No study sessions today. Plan one in the Calendar.",
        "ui-settings",
    ),
    entry("ui-settings-home-pill-exam", "exam", "ui-settings"),
    entry(
        "ui-settings-home-exam-items",
        "{ $title } ({ $count } items)",
        "ui-settings",
    ),
    entry(
        "ui-settings-home-exam-hint",
        "Starts a rehearsal run for this exam's scheduled items.",
        "ui-settings",
    ),
    entry("ui-settings-home-next-7-days", "Next 7 days", "ui-settings"),
    entry(
        "ui-settings-home-nothing-planned",
        "Nothing planned. Exams, tasks and deadlines you add show up here.",
        "ui-settings",
    ),
    entry(
        "ui-settings-home-recent-activity",
        "Recent activity",
        "ui-settings",
    ),
    entry(
        "ui-settings-home-recently-edited",
        "Recently edited",
        "ui-settings",
    ),
    entry(
        "ui-settings-home-no-items",
        "No items yet. Use Create to make your first one.",
        "ui-settings",
    ),
    entry("ui-settings-home-recent-runs", "Recent runs", "ui-settings"),
    entry(
        "ui-settings-home-not-rehearsed",
        "You have not rehearsed yet.",
        "ui-settings",
    ),
    entry("ui-settings-home-run-finished", "finished", "ui-settings"),
    entry(
        "ui-settings-home-run-stopped",
        "stopped early",
        "ui-settings",
    ),
    entry("ui-settings-home-run-typed", "typed answers", "ui-settings"),
    entry("ui-settings-home-run-flip", "flip cards", "ui-settings"),
    entry(
        "ui-settings-home-run-row",
        "{ $ago }: { $rated } rated, { $skipped } skipped, { $how } ({ $mode })",
        "ui-settings",
    ),
];
