//! Part 03 of the `ui-agent` entries of the key registry (EPIC-087).

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-agent` area (part 03).
pub const ENTRIES: &[KeyEntry] = &[
    entry("ui-agent-ollama-fit-unknown", "fit unknown", "ui-agent"),
    entry("ui-agent-ollama-installed-badge", "installed", "ui-agent"),
    entry(
        "ui-agent-ollama-suggestion-meta",
        "{ $params } { $quant }, download { $download }, needs { $memory } of memory",
        "ui-agent",
    ),
    entry("ui-agent-ollama-step-done", "done", "ui-agent"),
    entry("ui-agent-ollama-step-next", "next", "ui-agent"),
    entry("ui-agent-ollama-copy", "Copy", "ui-agent"),
    entry(
        "ui-agent-ollama-copy-hint",
        "Copies this command to the clipboard. Nothing runs until you run it.",
        "ui-agent",
    ),
    entry(
        "ui-agent-ollama-panel-title",
        "Set up a local model",
        "ui-agent",
    ),
    entry(
        "ui-agent-ollama-panel-intro",
        "Checks this computer and the Ollama service on this computer only. Nothing is downloaded, installed or started until you run a command yourself.",
        "ui-agent",
    ),
    entry("ui-agent-ollama-checking", "Checking...", "ui-agent"),
    entry("ui-agent-ollama-check", "Check this computer", "ui-agent"),
    entry(
        "ui-agent-ollama-check-hint",
        "Reads this computer's hardware and asks the local Ollama service what it has.",
        "ui-agent",
    ),
    entry(
        "ui-agent-ollama-not-checked",
        "Not checked yet.",
        "ui-agent",
    ),
    entry(
        "ui-agent-ollama-testing-prompt",
        "Testing { $name } with one short prompt...",
        "ui-agent",
    ),
    entry(
        "ui-agent-ollama-test-passed",
        "Test passed for { $name }: { $text }",
        "ui-agent",
    ),
    entry(
        "ui-agent-ollama-test-failed",
        "The test of { $name } failed: { $error }",
        "ui-agent",
    ),
    entry(
        "ui-agent-ollama-catalog-error",
        "The model list could not be read: { $error }",
        "ui-agent",
    ),
    entry("ui-agent-ollama-setup-steps", "Setup steps", "ui-agent"),
    entry("ui-agent-ollama-this-computer", "This computer", "ui-agent"),
    entry(
        "ui-agent-ollama-models",
        "Models for this computer",
        "ui-agent",
    ),
    entry(
        "ui-agent-ollama-models-hint",
        "Ranked by fit: the first ones run best here. Sizes come from the catalog.",
        "ui-agent",
    ),
    entry(
        "ui-agent-ollama-installed-heading",
        "Installed in Ollama",
        "ui-agent",
    ),
    entry("ui-agent-ollama-in-use", "In use", "ui-agent"),
    entry("ui-agent-ollama-testing", "Testing...", "ui-agent"),
    entry(
        "ui-agent-ollama-test-and-use",
        "Test and use { $name }",
        "ui-agent",
    ),
];
