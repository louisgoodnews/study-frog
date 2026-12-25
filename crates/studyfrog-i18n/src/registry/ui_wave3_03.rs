//! Wave 3 key registry entries, part 3: prompt run and canvas messages.

use super::KeyEntry;
use crate::registry::entry;

/// Wave 3 registry entries, part 3.
pub const ENTRIES: &[KeyEntry] = &[
    entry(
        "ui-agent-prompt-need-both",
        "Choose a prompt and a file first.",
        "ui-agent",
    ),
    entry(
        "ui-agent-prompt-need-prompt",
        "Choose a prompt first.",
        "ui-agent",
    ),
    entry(
        "ui-agent-prompt-need-answer",
        "Write an answer first.",
        "ui-agent",
    ),
    entry(
        "ui-agent-prompt-need-run",
        "Run a prompt first.",
        "ui-agent",
    ),
    entry(
        "ui-agent-prompt-turn-limit",
        "The limit of answers is reached: write the file now.",
        "ui-agent",
    ),
    entry(
        "ui-agent-prompt-reply-error",
        "The assistant could not do it: { $error }",
        "ui-agent",
    ),
    entry(
        "ui-agent-prompt-no-csv",
        "The answer holds no CSV block to import.",
        "ui-agent",
    ),
    entry(
        "ui-agent-prompt-nothing-back",
        "There is nothing to send back.",
        "ui-agent",
    ),
    entry(
        "ui-agent-prompts-save-failed",
        "Could not save the prompts: { $error }",
        "ui-agent",
    ),
    entry("ui-editor-canvas-new-note-label", "New note", "ui-editor"),
    entry(
        "ui-editor-canvas-parse-failed",
        "{ $path } cannot be read, so it was not changed: { $error }",
        "ui-editor",
    ),
    entry(
        "ui-editor-canvas-undo-plain",
        "Changed the canvas",
        "ui-editor",
    ),
    entry(
        "ui-editor-canvas-undo-stack",
        "Changed the canvas of { $stack }",
        "ui-editor",
    ),
    entry(
        "ui-editor-canvas-save-failed",
        "The canvas of { $stack } could not be saved: { $error }. The layout is kept; the next edit tries again.",
        "ui-editor",
    ),
    entry(
        "ui-editor-canvas-node-fallback",
        "Node { $id }",
        "ui-editor",
    ),
    entry(
        "ui-editor-canvas-preview-type",
        "**Type**: { $kind }",
        "ui-editor",
    ),
    entry(
        "ui-editor-canvas-preview-item-id",
        "**Item ID**: `{ $item_id }`",
        "ui-editor",
    ),
    entry(
        "ui-editor-canvas-preview-pos",
        "**Position**: ({ $x }, { $y })",
        "ui-editor",
    ),
];
