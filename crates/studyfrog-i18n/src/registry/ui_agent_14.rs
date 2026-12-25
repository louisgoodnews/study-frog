//! Part 14 of the `ui-agent` entries of the key registry (EPIC-087).

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-agent` area (part 14).
pub const ENTRIES: &[KeyEntry] = &[
    entry(
        "ui-agent-classroom-tasks-assign-groups",
        "Assign group task",
        "ui-agent",
    ),
    entry(
        "ui-agent-classroom-tasks-assign-groups-hint",
        "The teacher splits the students into groups of two and sets one task for each.",
        "ui-agent",
    ),
    entry(
        "ui-agent-classroom-tasks-empty",
        "No tasks yet. The teacher sets one when you ask for it.",
        "ui-agent",
    ),
    entry("ui-agent-classroom-tasks-active", "Active", "ui-agent"),
    entry(
        "ui-agent-classroom-tasks-completed",
        "Completed",
        "ui-agent",
    ),
    entry(
        "ui-agent-classroom-tasks-open",
        "Open { $title }",
        "ui-agent",
    ),
    entry(
        "ui-agent-classroom-tasks-open-hint",
        "Opens this task to see its prompt, roster and grade.",
        "ui-agent",
    ),
    entry(
        "ui-agent-classroom-tasks-assignee",
        "Assignee: { $name }",
        "ui-agent",
    ),
    entry("ui-agent-studio-cookbook", "Cookbook", "ui-agent"),
    entry("ui-agent-studio-insert", "Insert into editor", "ui-agent"),
    entry(
        "ui-agent-studio-insert-hint",
        "Adds this recipe to the end of the script in the active tab.",
        "ui-agent",
    ),
    entry("ui-agent-studio-run", "Run in console", "ui-agent"),
    entry(
        "ui-agent-studio-run-hint",
        "Runs this read-only recipe in a new tab; your current tab is kept.",
        "ui-agent",
    ),
    entry(
        "ui-agent-studio-heading",
        "FrogScript reference",
        "ui-agent",
    ),
    entry(
        "ui-agent-studio-search-hint",
        "Search name, type or category",
        "ui-agent",
    ),
    entry(
        "ui-agent-studio-returns",
        "Returns: { $returns }",
        "ui-agent",
    ),
    entry(
        "ui-agent-studio-add-example",
        "Add example to the script",
        "ui-agent",
    ),
    entry(
        "ui-agent-studio-add-example-hint",
        "Adds the example to the end of the script, where it can be run and changed.",
        "ui-agent",
    ),
];
