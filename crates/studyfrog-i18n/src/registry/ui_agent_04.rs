//! Part 04 of the `ui-agent` entries of the key registry (EPIC-087).

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-agent` area (part 04).
pub const ENTRIES: &[KeyEntry] = &[
    entry(
        "ui-agent-ollama-test-and-use-installed",
        "Test and use { $name } (installed)",
        "ui-agent",
    ),
    entry(
        "ui-agent-ollama-disabled-hint",
        "Start the Ollama service first; the test needs it.",
        "ui-agent",
    ),
    entry(
        "ui-agent-ollama-use-hint",
        "Sends one short prompt to this model on this computer. If it answers, it becomes the local model.",
        "ui-agent",
    ),
    entry(
        "ui-agent-chat-no-model",
        "No model is currently selected.",
        "ui-agent",
    ),
    entry(
        "ui-agent-chat-no-model-hint",
        "Connect a local model (Ollama, LM Studio) or remote provider (OpenAI, Claude) to chat.",
        "ui-agent",
    ),
    entry(
        "ui-agent-chat-go-connections",
        "Go to Connections…",
        "ui-agent",
    ),
    entry(
        "ui-agent-chat-go-connections-hint",
        "Opens the assistant's connections.",
        "ui-agent",
    ),
    entry("ui-agent-chat-with", "Chatting with { $name }", "ui-agent"),
    entry("ui-agent-chat-clear", "Clear chat", "ui-agent"),
    entry(
        "ui-agent-chat-clear-hint",
        "Removes the messages from the chat.",
        "ui-agent",
    ),
    entry(
        "ui-agent-chat-empty",
        "Ask questions about your study material, request explanations, or brainstorm study strategies.",
        "ui-agent",
    ),
    entry("ui-agent-chat-you", "You", "ui-agent"),
    entry("ui-agent-chat-assistant", "Assistant", "ui-agent"),
    entry("ui-agent-chat-thinking", "Thinking…", "ui-agent"),
    entry("ui-agent-chat-input-hint", "Type your message…", "ui-agent"),
    entry("ui-agent-chat-input-a11y", "Chat message", "ui-agent"),
    entry("ui-agent-chat-send", "Send", "ui-agent"),
    entry(
        "ui-agent-chat-send-hint",
        "Sends the message to the assistant.",
        "ui-agent",
    ),
    entry(
        "ui-agent-stream-thinking",
        "Thinking / Analyzing vault...",
        "ui-agent",
    ),
    entry("ui-agent-stream-error", "Error:", "ui-agent"),
    entry(
        "ui-agent-test-button",
        "Test connection to { $name }",
        "ui-agent",
    ),
    entry(
        "ui-agent-test-disabled-hint",
        "Allow sending to this provider first; the test is a real request.",
        "ui-agent",
    ),
    entry(
        "ui-agent-test-hint",
        "Send one tiny request (no text from your vault) and show whether it answers.",
        "ui-agent",
    ),
    entry("ui-agent-test-works", "Works: { $text }", "ui-agent"),
    entry(
        "ui-agent-test-failed",
        "Connection test failed: { $error }",
        "ui-agent",
    ),
];
