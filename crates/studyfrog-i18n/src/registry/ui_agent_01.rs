//! Part 01 of the `ui-agent` entries of the key registry (EPIC-087).

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-agent` area (part 01).
pub const ENTRIES: &[KeyEntry] = &[
    entry(
        "ui-agent-conn-intro",
        "Connect a model that runs on this computer (Ollama and similar) or at a provider (OpenAI, Anthropic and similar). The assistant only proposes changes; you decide what is applied. API keys are kept in a private file in your config folder, never in the vault.",
        "ui-agent",
    ),
    entry(
        "ui-agent-conn-model-host",
        "{ $model } · { $host }",
        "ui-agent",
    ),
    entry("ui-agent-conn-use", "Use { $name }", "ui-agent"),
    entry(
        "ui-agent-conn-use-hint",
        "Uses this connection for the chat and the other parts.",
        "ui-agent",
    ),
    entry("ui-agent-conn-local", "runs on this computer", "ui-agent"),
    entry(
        "ui-agent-conn-allow",
        "Allow sending text from my vault to { $host }",
        "ui-agent",
    ),
    entry("ui-agent-conn-key-saved", "API key saved", "ui-agent"),
    entry("ui-agent-conn-no-key", "no API key", "ui-agent"),
    entry("ui-agent-conn-remove", "Remove { $name }", "ui-agent"),
    entry(
        "ui-agent-conn-remove-hint",
        "Removes this key from the list; it can be added again.",
        "ui-agent",
    ),
    entry("ui-agent-conn-suggested", "Suggested models:", "ui-agent"),
    entry(
        "ui-agent-conn-suggested-hint",
        "Fills in the Model field with this model.",
        "ui-agent",
    ),
    entry("ui-agent-headline", "Assistant", "ui-agent"),
    entry("ui-agent-tab-chat", "Chat", "ui-agent"),
    entry("ui-agent-tab-connections", "Connections", "ui-agent"),
    entry("ui-agent-tab-wiki", "Work the vault", "ui-agent"),
    entry("ui-agent-tab-exam", "Exam me", "ui-agent"),
    entry("ui-agent-tab-progress", "My progress", "ui-agent"),
    entry("ui-agent-tab-prompts", "Prompts", "ui-agent"),
    entry(
        "ui-agent-tab-hint",
        "Shows this part of the assistant.",
        "ui-agent",
    ),
    entry("ui-agent-new-conn-heading", "New connection", "ui-agent"),
    entry(
        "ui-agent-new-conn-protocol-hint",
        "Chooses this kind of service for the new connection.",
        "ui-agent",
    ),
    entry("ui-agent-new-conn-name", "Connection name", "ui-agent"),
    entry(
        "ui-agent-new-conn-name-hint",
        "e.g. Local Llama",
        "ui-agent",
    ),
    entry("ui-agent-new-conn-address", "Address", "ui-agent"),
];
