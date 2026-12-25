//! Wave 3 key registry entries, part 2: assistant and classroom prompts.

use super::KeyEntry;
use crate::registry::entry;

/// Wave 3 registry entries, part 2.
pub const ENTRIES: &[KeyEntry] = &[
    entry(
        "ui-agent-chat-choose-model",
        "No model selected. Choose a model in Connections first.",
        "ui-agent",
    ),
    entry("ui-agent-chat-error-reply", "Error: { $error }", "ui-agent"),
    entry(
        "ui-agent-conn-need-key",
        "A remote connection needs an API key.",
        "ui-agent",
    ),
    entry(
        "ui-agent-exam-bad-count",
        "The number of questions is between 1 and 50.",
        "ui-agent",
    ),
    entry(
        "ui-agent-progress-no-model",
        "No model is connected, so the report is not written here. Copy the prompt into any AI chat, or connect a model on the Connections tab.",
        "ui-agent",
    ),
    entry(
        "ui-agent-progress-not-allowed",
        "Sending text to { $name } is not allowed yet. Allow it on the Connections tab, or copy the prompt into any AI chat.",
        "ui-agent",
    ),
    entry(
        "ui-agent-no-model-selected",
        "No model selected.",
        "ui-agent",
    ),
    entry(
        "ui-agent-wiki-accept-one",
        "Accept at least one change first.",
        "ui-agent",
    ),
    entry(
        "ui-agent-exam-empty-stacks",
        "The chosen stacks have no cards or questions to ask.",
        "ui-agent",
    ),
    entry(
        "ui-agent-need-connection",
        "Choose a connection first (the Connections tab).",
        "ui-agent",
    ),
    entry(
        "ui-agent-need-stacks",
        "Tick the stacks the assistant may read.",
        "ui-agent",
    ),
    entry(
        "ui-agent-need-allow",
        "Allow sending text to { $name } on the Connections tab first.",
        "ui-agent",
    ),
    entry(
        "ui-agent-classroom-no-user-task",
        "This session has no user to set a task for.",
        "ui-agent",
    ),
    entry(
        "ui-agent-classroom-need-source",
        "Choose at least one stack or PDF to teach from.",
        "ui-agent",
    ),
    entry(
        "ui-agent-classroom-only-student",
        "Only a simulated student can ask a question.",
        "ui-agent",
    ),
];
