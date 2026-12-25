//! Part 12 of the `ui-agent` entries of the key registry (EPIC-087).

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-agent` area (part 12).
pub const ENTRIES: &[KeyEntry] = &[
    entry("ui-agent-classroom-close-task", "Close task", "ui-agent"),
    entry(
        "ui-agent-classroom-close-task-hint",
        "Closes this task and returns to the list.",
        "ui-agent",
    ),
    entry(
        "ui-agent-classroom-rubric",
        "Rubric: { $rubric }",
        "ui-agent",
    ),
    entry(
        "ui-agent-classroom-thread-title",
        "{ $name } thread",
        "ui-agent",
    ),
    entry(
        "ui-agent-classroom-thread-empty",
        "No messages yet. Write to your group; your teammates will answer.",
        "ui-agent",
    ),
    entry(
        "ui-agent-classroom-grade-heading",
        "Teacher's grade",
        "ui-agent",
    ),
    entry(
        "ui-agent-classroom-grade-score",
        "Score: { $points } of { $max }",
        "ui-agent",
    ),
    entry(
        "ui-agent-classroom-grade-letter",
        "Grade: { $letter }",
        "ui-agent",
    ),
    entry("ui-agent-classroom-grade-feedback", "Feedback", "ui-agent"),
    entry(
        "ui-agent-classroom-grade-not-checked",
        "Not checked",
        "ui-agent",
    ),
    entry("ui-agent-classroom-grade-met", "Met", "ui-agent"),
    entry("ui-agent-classroom-grade-missing", "Missing", "ui-agent"),
    entry(
        "ui-agent-classroom-grade-point-a11y",
        "Rubric point { $verdict }",
        "ui-agent",
    ),
    entry(
        "ui-agent-classroom-saved-empty",
        "No saved sessions yet. Start one above; it is kept here.",
        "ui-agent",
    ),
    entry(
        "ui-agent-classroom-saved-topic",
        "Topic: { $topic }",
        "ui-agent",
    ),
    entry("ui-agent-classroom-saved-resume", "Resume", "ui-agent"),
    entry(
        "ui-agent-classroom-saved-resume-hint",
        "Opens this session where it left off.",
        "ui-agent",
    ),
    entry("ui-agent-classroom-saved-export", "Export", "ui-agent"),
    entry(
        "ui-agent-classroom-saved-export-hint",
        "Writes the transcript as Markdown into the vault's exports folder.",
        "ui-agent",
    ),
    entry(
        "ui-agent-classroom-saved-export-a11y",
        "Export { $title } to Markdown",
        "ui-agent",
    ),
    entry("ui-agent-classroom-saved-delete", "Delete", "ui-agent"),
    entry(
        "ui-agent-classroom-saved-delete-hint",
        "Asks for confirmation before this session is deleted.",
        "ui-agent",
    ),
    entry(
        "ui-agent-classroom-saved-delete-a11y",
        "Delete { $title }",
        "ui-agent",
    ),
    entry(
        "ui-agent-classroom-saved-confirm-ask",
        "Delete this session for good?",
        "ui-agent",
    ),
    entry(
        "ui-agent-classroom-saved-confirm-yes",
        "Confirm delete",
        "ui-agent",
    ),
];
