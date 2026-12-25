//! Part 05 of the `ui-agent` entries of the key registry (EPIC-087).

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-agent` area (part 05).
pub const ENTRIES: &[KeyEntry] = &[
    entry("ui-agent-exam-verdict-correct", "correct", "ui-agent"),
    entry("ui-agent-exam-verdict-partial", "partly right", "ui-agent"),
    entry("ui-agent-exam-verdict-incorrect", "not right", "ui-agent"),
    entry(
        "ui-agent-exam-count-label",
        "Number of questions",
        "ui-agent",
    ),
    entry("ui-agent-exam-count-hint", "5", "ui-agent"),
    entry("ui-agent-exam-start", "Start exam", "ui-agent"),
    entry(
        "ui-agent-exam-start-hint",
        "Starts the exam now.",
        "ui-agent",
    ),
    entry("ui-agent-exam-examiner", "Examiner", "ui-agent"),
    entry("ui-agent-exam-your-answer", "Your answer", "ui-agent"),
    entry("ui-agent-exam-send-answer", "Send answer", "ui-agent"),
    entry(
        "ui-agent-exam-send-answer-hint",
        "Sends your answer.",
        "ui-agent",
    ),
    entry("ui-agent-exam-result", "Result", "ui-agent"),
    entry(
        "ui-agent-exam-result-line",
        "{ $title }: { $verdict }",
        "ui-agent",
    ),
    entry(
        "ui-agent-exam-recorded",
        "Recorded { $n } reviews.",
        "ui-agent",
    ),
    entry(
        "ui-agent-exam-record-note",
        "Recording counts these as reviews and updates your schedule.",
        "ui-agent",
    ),
    entry("ui-agent-exam-record", "Record as reviews", "ui-agent"),
    entry(
        "ui-agent-exam-record-hint",
        "Records these answers as reviews, so they count for scheduling.",
        "ui-agent",
    ),
    entry(
        "ui-agent-mcp-intro",
        "Other AI tools can read this vault through the Model Context Protocol and propose changes, which wait for you under \"Work the vault\". Paste this block into their settings.",
        "ui-agent",
    ),
    entry("ui-agent-mcp-copy", "Copy MCP server config", "ui-agent"),
    entry(
        "ui-agent-mcp-copy-hint",
        "Copies the configuration for this server.",
        "ui-agent",
    ),
    entry(
        "ui-agent-progress-heading",
        "Your progress, in plain language",
        "ui-agent",
    ),
    entry(
        "ui-agent-progress-intro",
        "A plain-language look at your reviews, retention, workload and weak spots, built only from your own vault's numbers.",
        "ui-agent",
    ),
    entry("ui-agent-progress-writing", "Writing…", "ui-agent"),
    entry(
        "ui-agent-progress-explain",
        "Explain my progress",
        "ui-agent",
    ),
    entry(
        "ui-agent-progress-explain-hint",
        "Reads your numbers and writes a plain-language report.",
        "ui-agent",
    ),
];
