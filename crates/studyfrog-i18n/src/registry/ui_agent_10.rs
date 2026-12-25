//! Part 10 of the `ui-agent` entries of the key registry (EPIC-087).

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-agent` area (part 10).
pub const ENTRIES: &[KeyEntry] = &[
    entry(
        "ui-agent-wiki-no-conn",
        "No connection chosen: add one on the Connections tab.",
        "ui-agent",
    ),
    entry(
        "ui-agent-wiki-stacks",
        "Stacks the assistant may read",
        "ui-agent",
    ),
    entry("ui-agent-wiki-stack", "Stack: { $title }", "ui-agent"),
    entry(
        "ui-agent-wiki-waiting",
        "Waiting for the model…",
        "ui-agent",
    ),
    entry(
        "ui-agent-wiki-instruction",
        "What should the assistant do?",
        "ui-agent",
    ),
    entry("ui-agent-wiki-ask", "Ask the assistant", "ui-agent"),
    entry(
        "ui-agent-wiki-ask-hint",
        "Asks the assistant about this.",
        "ui-agent",
    ),
    entry(
        "ui-agent-wiki-applied",
        "Applied: { $created } created, { $updated } updated.",
        "ui-agent",
    ),
    entry("ui-agent-wiki-this-computer", "this computer", "ui-agent"),
    entry(
        "ui-agent-wiki-send-summary",
        "This sends the text of { $items } items ({ $chars } characters) to { $host }.",
        "ui-agent",
    ),
    entry(
        "ui-agent-wiki-left-out",
        "{ $count } more items do not fit and are left out.",
        "ui-agent",
    ),
    entry(
        "ui-agent-wiki-cancel-hint",
        "Closes this without making the change.",
        "ui-agent",
    ),
    entry("ui-agent-classroom-headline", "Classroom", "ui-agent"),
    entry("ui-agent-classroom-tab-setup", "Set up", "ui-agent"),
    entry(
        "ui-agent-classroom-tab-setup-hint",
        "Starts a new lecture session.",
        "ui-agent",
    ),
    entry("ui-agent-classroom-tab-saved", "Saved sessions", "ui-agent"),
    entry(
        "ui-agent-classroom-tab-saved-hint",
        "Resumes, exports or deletes a saved session.",
        "ui-agent",
    ),
    entry(
        "ui-agent-classroom-continue",
        "Continue lecture",
        "ui-agent",
    ),
    entry(
        "ui-agent-classroom-continue-hint",
        "The teacher explains the next part of the material.",
        "ui-agent",
    ),
    entry(
        "ui-agent-classroom-ask-student",
        "Ask { $name }",
        "ui-agent",
    ),
    entry(
        "ui-agent-classroom-ask-student-hint",
        "This student asks the teacher a question.",
        "ui-agent",
    ),
    entry("ui-agent-classroom-assign", "Assign task", "ui-agent"),
    entry(
        "ui-agent-classroom-assign-hint",
        "The teacher sets one task for you.",
        "ui-agent",
    ),
    entry(
        "ui-agent-classroom-task-set",
        "Task set: { $title }",
        "ui-agent",
    ),
    entry(
        "ui-agent-classroom-composer-hint",
        "Ask the teacher or comment…",
        "ui-agent",
    ),
];
