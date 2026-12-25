//! Part 06 of the `ui-agent` entries of the key registry (EPIC-087).

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-agent` area (part 06).
pub const ENTRIES: &[KeyEntry] = &[
    entry(
        "ui-agent-progress-copy-report",
        "Copy the report",
        "ui-agent",
    ),
    entry(
        "ui-agent-progress-copy-report-hint",
        "Copies the report to the clipboard.",
        "ui-agent",
    ),
    entry(
        "ui-agent-progress-copy-prompt",
        "Copy the prompt",
        "ui-agent",
    ),
    entry(
        "ui-agent-progress-copy-prompt-hint",
        "Copies the grounded prompt, to paste into any AI chat.",
        "ui-agent",
    ),
    entry(
        "ui-agent-prompt-answer-heading",
        "The assistant's answer",
        "ui-agent",
    ),
    entry("ui-agent-prompt-copy-answer", "Copy the answer", "ui-agent"),
    entry(
        "ui-agent-prompt-copy-answer-hint",
        "Copies the answer to the clipboard.",
        "ui-agent",
    ),
    entry(
        "ui-agent-prompt-import-answer",
        "Import this answer…",
        "ui-agent",
    ),
    entry(
        "ui-agent-prompt-import-answer-hint",
        "Shows a preview first; nothing is written yet.",
        "ui-agent",
    ),
    entry(
        "ui-agent-prompt-run-heading",
        "Run a prompt with the assistant",
        "ui-agent",
    ),
    entry(
        "ui-agent-prompt-run-intro",
        "Uses the connection chosen on the Connections tab. The file is read here; you see exactly what would be sent and nothing is sent until you press Send.",
        "ui-agent",
    ),
    entry("ui-agent-prompt-working", "Working…", "ui-agent"),
    entry("ui-agent-prompt-choose", "Choose a prompt", "ui-agent"),
    entry("ui-agent-prompt-label", "Prompt", "ui-agent"),
    entry(
        "ui-agent-prompt-choose-hint",
        "Chooses this prompt to run with the assistant.",
        "ui-agent",
    ),
    entry("ui-agent-prompt-file-label", "File to attach", "ui-agent"),
    entry(
        "ui-agent-prompt-file-hint",
        "/path/to/notes.txt",
        "ui-agent",
    ),
    entry("ui-agent-prompt-browse", "Choose file…", "ui-agent"),
    entry(
        "ui-agent-prompt-browse-hint",
        "Opens a dialog to pick a file.",
        "ui-agent",
    ),
    entry(
        "ui-agent-prompt-prepare",
        "Show what will be sent",
        "ui-agent",
    ),
    entry(
        "ui-agent-prompt-prepare-hint",
        "Shows the text that would be sent before you send it.",
        "ui-agent",
    ),
    entry("ui-agent-prompt-no-connection", "no connection", "ui-agent"),
    entry(
        "ui-agent-prompt-place-local",
        "on this computer",
        "ui-agent",
    ),
    entry(
        "ui-agent-prompt-place-remote",
        "to a provider over the network",
        "ui-agent",
    ),
    entry(
        "ui-agent-prompt-send-summary",
        "This will be sent to { $name } ({ $place }): { $chars } characters.",
        "ui-agent",
    ),
];
