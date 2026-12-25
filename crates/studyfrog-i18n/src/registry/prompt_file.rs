//! The `prompt-file` entries of the key registry: the Builder's saved prompts (EPIC-095 slice 7). Generated from
//! `locales/en/common.ftl`.

use super::{KeyEntry, entry};

/// Registry entries of the Builder's toolbar for saved prompts, in the `common` area.
pub const PROMPT_FILE: &[KeyEntry] = &[
    entry("prompt-file-name-label", "Name", "common"),
    entry(
        "prompt-file-name-hint",
        "The name of the saved prompt",
        "common",
    ),
    entry("prompt-file-save", "Save", "common"),
    entry(
        "prompt-file-save-hint",
        "Saves the graph in the prompts folder under the name above, or under its own name when the box is empty.",
        "common",
    ),
    entry("prompt-file-open", "Open a saved prompt", "common"),
    entry("prompt-file-none", "No saved prompts yet.", "common"),
    entry("prompt-file-rename", "Rename", "common"),
    entry(
        "prompt-file-rename-hint",
        "Renames the open saved prompt to the name above.",
        "common",
    ),
    entry("prompt-file-discard", "Discard changes and open", "common"),
    entry("prompt-file-saved", "Saved as { $name }.", "common"),
    entry("prompt-file-opened", "Opened { $name }.", "common"),
    entry("prompt-file-renamed", "Renamed to { $name }.", "common"),
    entry(
        "prompt-file-name-empty",
        "Give the prompt a name first.",
        "common",
    ),
    entry(
        "prompt-file-name-not-file",
        "{ $name } cannot be a file name.",
        "common",
    ),
    entry(
        "prompt-file-name-builtin",
        "{ $name } is a built-in prompt, so it cannot be changed.",
        "common",
    ),
    entry(
        "prompt-file-name-taken",
        "A saved prompt named { $name } already exists.",
        "common",
    ),
    entry(
        "prompt-file-failed",
        "The change was not made. { $why }",
        "common",
    ),
    entry(
        "prompt-file-no-home",
        "No home folder is known, so saved prompts cannot be read or written.",
        "common",
    ),
    entry(
        "prompt-file-no-graph",
        "There is no graph to save. Load or open one first.",
        "common",
    ),
    entry(
        "prompt-file-no-open",
        "Open a saved prompt before renaming it.",
        "common",
    ),
    entry(
        "prompt-file-rename-unsaved",
        "Save the graph before renaming the prompt.",
        "common",
    ),
    entry(
        "prompt-file-unsaved",
        "The graph has unsaved changes. Choose the prompt again to discard them.",
        "common",
    ),
    entry("prompt-file-delete", "Delete", "common"),
    entry(
        "prompt-file-delete-hint",
        "Deletes the open saved prompt from the prompts folder.",
        "common",
    ),
    entry("prompt-file-delete-confirm", "Confirm delete", "common"),
    entry("prompt-file-deleted", "Deleted { $name }.", "common"),
    entry("prompt-file-export", "Export .md", "common"),
    entry(
        "prompt-file-export-hint",
        "Exports the compiled prompt as a Markdown file to a folder you choose.",
        "common",
    ),
    entry("prompt-file-exported", "Exported { $name }.md.", "common"),
    entry(
        "prompt-file-export-cancelled",
        "Export cancelled.",
        "common",
    ),
];
