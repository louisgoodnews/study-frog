//! Part 15 of the `ui-agent` entries of the key registry (EPIC-087).

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-agent` area (part 15).
pub(super) const ENTRIES: &[KeyEntry] = &[
    entry(
        "ui-agent-change-create-note",
        "New note \"{ $title }\" in { $stack }",
        "ui-agent",
    ),
    entry(
        "ui-agent-change-create-card",
        "New card in { $stack }: { $front }",
        "ui-agent",
    ),
    entry("ui-agent-change-front", "Front: { $front }", "ui-agent"),
    entry("ui-agent-change-back", "Back: { $back }", "ui-agent"),
    entry(
        "ui-agent-change-create-question",
        "New question in { $stack }: { $prompt }",
        "ui-agent",
    ),
    entry("ui-agent-change-prompt", "Prompt: { $prompt }", "ui-agent"),
    entry(
        "ui-agent-change-reference",
        "Reference answer: { $reference }",
        "ui-agent",
    ),
    entry(
        "ui-agent-change-create-page",
        "New help page \"{ $name }\"",
        "ui-agent",
    ),
    entry(
        "ui-agent-change-update-page",
        "Change your help page \"{ $name }\"",
        "ui-agent",
    ),
    entry(
        "ui-agent-change-update-item",
        "Change item { $uid }",
        "ui-agent",
    ),
    entry(
        "ui-agent-change-log-diary",
        "New diary entry for { $date }",
        "ui-agent",
    ),
    entry(
        "ui-agent-change-plan-session",
        "Plan \"{ $title }\" on { $date } at { $hour }:{ $min } ({ $duration } min)",
        "ui-agent",
    ),
    entry("ui-agent-change-plan-kind", "Kind: { $kind }", "ui-agent"),
    entry(
        "ui-agent-change-plan-stack",
        "Stack: { $stack }",
        "ui-agent",
    ),
    entry("ui-agent-change-plan-none", "none", "ui-agent"),
    entry(
        "ui-agent-change-diary-studied",
        "Studied { $minutes } min.",
        "ui-agent",
    ),
    entry(
        "ui-agent-change-diary-ratings",
        "Ratings: { $ratings }",
        "ui-agent",
    ),
    entry("ui-agent-ollama-pill-missing", "missing", "ui-agent"),
    entry(
        "ui-agent-ollama-pill-not-running",
        "not running",
        "ui-agent",
    ),
    entry("ui-agent-ollama-pill-no-models", "no models", "ui-agent"),
    entry("ui-agent-ollama-pill-ready", "ready", "ui-agent"),
    entry(
        "ui-agent-ollama-msg-missing",
        "Ollama is not installed on this computer.",
        "ui-agent",
    ),
    entry(
        "ui-agent-ollama-msg-not-running",
        "Ollama is installed but not running at { $address }.",
        "ui-agent",
    ),
    entry(
        "ui-agent-ollama-msg-no-models",
        "Ollama { $version } is running and has no models yet.",
        "ui-agent",
    ),
    entry(
        "ui-agent-ollama-msg-ready",
        "Ollama { $version } is ready with { $count } model(s).",
        "ui-agent",
    ),
    entry(
        "ui-agent-ollama-version-unknown",
        "(version unknown)",
        "ui-agent",
    ),
    entry("ui-agent-classroom-task-solo", "Solo", "ui-agent"),
    entry("ui-agent-classroom-task-solo-a11y", "Solo task", "ui-agent"),
    entry("ui-agent-classroom-task-group", "Group", "ui-agent"),
    entry(
        "ui-agent-classroom-task-group-a11y",
        "Group task",
        "ui-agent",
    ),
    entry(
        "ui-agent-classroom-task-status-assigned",
        "assigned",
        "ui-agent",
    ),
    entry(
        "ui-agent-classroom-task-status-submitted",
        "submitted",
        "ui-agent",
    ),
    entry(
        "ui-agent-classroom-task-status-graded",
        "graded",
        "ui-agent",
    ),
    entry(
        "ui-agent-classroom-task-status-a11y",
        "Status: { $status }",
        "ui-agent",
    ),
];
