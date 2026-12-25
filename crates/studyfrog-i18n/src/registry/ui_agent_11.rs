//! Part 11 of the `ui-agent` entries of the key registry (EPIC-087).

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-agent` area (part 11).
pub const ENTRIES: &[KeyEntry] = &[
    entry(
        "ui-agent-classroom-composer-a11y",
        "Message to the teacher",
        "ui-agent",
    ),
    entry(
        "ui-agent-classroom-send-hint",
        "Sends your message to the teacher.",
        "ui-agent",
    ),
    entry("ui-agent-classroom-back", "Back to setup", "ui-agent"),
    entry(
        "ui-agent-classroom-back-hint",
        "Leaves this session. It stays saved in the vault.",
        "ui-agent",
    ),
    entry(
        "ui-agent-classroom-not-started",
        "The lecture has not started. Continue the lecture to hear the teacher.",
        "ui-agent",
    ),
    entry("ui-agent-classroom-unknown", "Unknown", "ui-agent"),
    entry("ui-agent-classroom-role-teacher", "Teacher", "ui-agent"),
    entry(
        "ui-agent-classroom-role-teacher-a11y",
        "Teacher role",
        "ui-agent",
    ),
    entry("ui-agent-classroom-role-student", "Student", "ui-agent"),
    entry(
        "ui-agent-classroom-role-student-a11y",
        "Student role",
        "ui-agent",
    ),
    entry("ui-agent-classroom-role-user", "User", "ui-agent"),
    entry("ui-agent-classroom-role-user-a11y", "User role", "ui-agent"),
    entry(
        "ui-agent-classroom-role-unknown-a11y",
        "Unknown role",
        "ui-agent",
    ),
    entry(
        "ui-agent-classroom-group-hint",
        "Message your group",
        "ui-agent",
    ),
    entry(
        "ui-agent-classroom-group-a11y",
        "Message to your group",
        "ui-agent",
    ),
    entry("ui-agent-classroom-group-send", "Send to group", "ui-agent"),
    entry(
        "ui-agent-classroom-group-send-hint",
        "Your teammates answer after your message.",
        "ui-agent",
    ),
    entry(
        "ui-agent-classroom-answer-locked",
        "Your answer (turned in, locked)",
        "ui-agent",
    ),
    entry(
        "ui-agent-classroom-ask-grade",
        "Ask the teacher to grade",
        "ui-agent",
    ),
    entry(
        "ui-agent-classroom-ask-grade-hint",
        "The teacher grades the answer against the rubric.",
        "ui-agent",
    ),
    entry(
        "ui-agent-classroom-draft-heading",
        "Shared answer (draft)",
        "ui-agent",
    ),
    entry(
        "ui-agent-classroom-draft-hint",
        "Draft the answer for your group here",
        "ui-agent",
    ),
    entry("ui-agent-classroom-turn-in", "Turn in", "ui-agent"),
    entry(
        "ui-agent-classroom-turn-in-hint",
        "Locks this answer. It cannot be changed after you turn it in.",
        "ui-agent",
    ),
    entry(
        "ui-agent-classroom-other-students",
        "This task is set for other students. You can read it, but not answer it.",
        "ui-agent",
    ),
];
