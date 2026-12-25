//! Part 13 of the `ui-agent` entries of the key registry (EPIC-087).

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-agent` area (part 13).
pub const ENTRIES: &[KeyEntry] = &[
    entry(
        "ui-agent-classroom-saved-confirm-yes-hint",
        "Deletes the session and its transcript. This cannot be undone.",
        "ui-agent",
    ),
    entry(
        "ui-agent-classroom-saved-confirm-keep",
        "Keep it",
        "ui-agent",
    ),
    entry(
        "ui-agent-classroom-saved-confirm-keep-hint",
        "Keeps the session; nothing is deleted.",
        "ui-agent",
    ),
    entry(
        "ui-agent-classroom-saved-resume-a11y",
        "Resume { $title }",
        "ui-agent",
    ),
    entry(
        "ui-agent-classroom-saved-meta",
        "{ $date } · { $turns } turns · { $tasks } tasks",
        "ui-agent",
    ),
    entry("ui-agent-classroom-saved-none", "none", "ui-agent"),
    entry(
        "ui-agent-classroom-saved-missing-stack",
        "a stack no longer in the vault",
        "ui-agent",
    ),
    entry(
        "ui-agent-classroom-saved-missing-pdf",
        "a PDF no longer in the library",
        "ui-agent",
    ),
    entry("ui-agent-classroom-saved-note", "a note", "ui-agent"),
    entry(
        "ui-agent-classroom-setup-heading",
        "New classroom session",
        "ui-agent",
    ),
    entry(
        "ui-agent-classroom-setup-teach-from",
        "Teach from",
        "ui-agent",
    ),
    entry(
        "ui-agent-classroom-setup-start",
        "Start session",
        "ui-agent",
    ),
    entry(
        "ui-agent-classroom-setup-start-hint",
        "Creates the session. No model is called until you continue the lecture.",
        "ui-agent",
    ),
    entry("ui-agent-classroom-setup-title", "Title", "ui-agent"),
    entry(
        "ui-agent-classroom-setup-title-a11y",
        "Session title",
        "ui-agent",
    ),
    entry(
        "ui-agent-classroom-setup-no-model",
        "Connect a model in Assistant first.",
        "ui-agent",
    ),
    entry("ui-agent-classroom-setup-local", "local", "ui-agent"),
    entry("ui-agent-classroom-setup-remote", "remote", "ui-agent"),
    entry(
        "ui-agent-classroom-setup-model-item",
        "{ $name } ({ $kind }, { $model })",
        "ui-agent",
    ),
    entry(
        "ui-agent-classroom-setup-model-hint",
        "Uses this model for the session.",
        "ui-agent",
    ),
    entry(
        "ui-agent-classroom-setup-students",
        "Simulated students",
        "ui-agent",
    ),
    entry(
        "ui-agent-classroom-setup-no-students",
        "No simulated students: the teacher and you only.",
        "ui-agent",
    ),
    entry(
        "ui-agent-classroom-setup-personas",
        "Personas: { $names }",
        "ui-agent",
    ),
    entry(
        "ui-agent-classroom-setup-no-sources",
        "Add a stack or a PDF to the vault first.",
        "ui-agent",
    ),
    entry(
        "ui-agent-classroom-tasks-heading",
        "Assignments",
        "ui-agent",
    ),
];
