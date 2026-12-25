//! Part 07 of the `ui-agent` entries of the key registry (EPIC-087).

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-agent` area (part 07).
pub const ENTRIES: &[KeyEntry] = &[
    entry(
        "ui-agent-prompt-send-summary-cut",
        "This will be sent to { $name } ({ $place }): { $chars } characters, the file cut to fit.",
        "ui-agent",
    ),
    entry(
        "ui-agent-prompt-show-outgoing",
        "Show the text that will be sent",
        "ui-agent",
    ),
    entry("ui-agent-prompt-dont-send", "Don't send", "ui-agent"),
    entry(
        "ui-agent-prompt-dont-send-hint",
        "Keeps the message here without sending it.",
        "ui-agent",
    ),
    entry("ui-agent-prompts-all", "All", "ui-agent"),
    entry(
        "ui-agent-prompts-all-hint",
        "Shows the prompts of every category.",
        "ui-agent",
    ),
    entry(
        "ui-agent-prompts-category-hint",
        "Shows the prompts of this category.",
        "ui-agent",
    ),
    entry(
        "ui-agent-prompts-moved",
        "The prompts have their own screen now: copy, save or run them there.",
        "ui-agent",
    ),
    entry("ui-agent-prompts-open", "Open Prompts", "ui-agent"),
    entry(
        "ui-agent-prompts-open-hint",
        "Opens the prompts screen.",
        "ui-agent",
    ),
    entry(
        "ui-agent-prompts-intro",
        "Prompts for any AI chat. Copy one, attach your file (notes, code, data or text from a PDF) and paste the answer into a file ending in .csv; then import it. No connection to an assistant is needed.",
        "ui-agent",
    ),
    entry("ui-agent-prompts-search", "Search prompts", "ui-agent"),
    entry(
        "ui-agent-prompts-search-hint",
        "Search by title, category or what it is for",
        "ui-agent",
    ),
    entry(
        "ui-agent-prompts-save-all",
        "Save all prompts to a folder…",
        "ui-agent",
    ),
    entry(
        "ui-agent-prompts-save-all-hint",
        "Saves every prompt as a file in a folder you choose.",
        "ui-agent",
    ),
    entry("ui-agent-prompts-empty", "No prompt matches.", "ui-agent"),
    entry(
        "ui-agent-prompts-option-hint",
        "Uses this value for the prompt.",
        "ui-agent",
    ),
    entry("ui-agent-prompts-copy", "Copy to clipboard", "ui-agent"),
    entry(
        "ui-agent-prompts-copy-hint",
        "Paste it into any AI chat and attach your file.",
        "ui-agent",
    ),
    entry("ui-agent-prompts-save-md", "Save as .md", "ui-agent"),
    entry(
        "ui-agent-prompts-save-md-hint",
        "Saves this as a Markdown file.",
        "ui-agent",
    ),
    entry("ui-agent-prompts-run", "Run with the assistant", "ui-agent"),
    entry(
        "ui-agent-prompts-run-hint",
        "Choose it below, then attach a file.",
        "ui-agent",
    ),
    entry("ui-agent-prompts-show", "Show the prompt", "ui-agent"),
    entry(
        "ui-agent-mcp-approve-ask",
        "Allow Assistant to run tool { $tool } on server { $server }?",
        "ui-agent",
    ),
];
