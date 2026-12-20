//! The `agent` entries of the key registry: the assistant's questions in the prompt run (TASK-0373). Generated from `locales/en`.

use super::{KeyEntry, entry};

/// Registry entries of the `agent` area, the assistant's questions.
pub const AGENT: &[KeyEntry] = &[
    entry("agent-ask-heading", "The assistant's questions", "agent"),
    entry("agent-ask-answer-label", "Your answer", "agent"),
    entry(
        "agent-ask-answer-placeholder",
        "Answer the questions here.",
        "agent",
    ),
    entry("agent-ask-send", "Send answer", "agent"),
    entry(
        "agent-ask-send-hint",
        "Shows what will be sent; nothing is sent until you press Send.",
        "agent",
    ),
    entry("agent-ask-answers-left", "{ $left } answers left.", "agent"),
    entry("agent-ask-write-now", "Write the file now", "agent"),
    entry(
        "agent-ask-write-now-hint",
        "Asks the assistant to write the file with what it has. Shown before it is sent.",
        "agent",
    ),
];
