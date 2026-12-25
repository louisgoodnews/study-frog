//! Part 05 of the `ui-modals` entries of the key registry (EPIC-087).

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-modals` area (part 05).
pub(super) const ENTRIES: &[KeyEntry] = &[
    entry(
        "ui-modals-fields-inside-stack",
        "Inside stack (optional)",
        "ui-modals",
    ),
    entry(
        "ui-modals-fields-no-stack",
        "There is no stack yet. Every card and question lives in a stack: create a stack first.",
        "ui-modals",
    ),
    entry(
        "ui-modals-fields-none-root",
        "None (Vault root)",
        "ui-modals",
    ),
    entry("ui-modals-fields-none-top", "None (top level)", "ui-modals"),
    entry("ui-modals-fields-parent-stack", "Parent stack", "ui-modals"),
    entry("ui-modals-fields-remind-me", "Remind me:", "ui-modals"),
    entry(
        "ui-modals-formats-copy-prompt",
        "Copy a prompt that makes this file",
        "ui-modals",
    ),
    entry(
        "ui-modals-formats-copy-prompt-hint",
        "Paste it into an AI chat and attach your material.",
        "ui-modals",
    ),
    entry(
        "ui-modals-formats-files",
        "Files: { $extensions }",
        "ui-modals",
    ),
    entry(
        "ui-modals-formats-heading",
        "Which files can I import?",
        "ui-modals",
    ),
    entry(
        "ui-modals-formats-more-prompts",
        "More prompts…",
        "ui-modals",
    ),
    entry(
        "ui-modals-formats-more-prompts-hint",
        "Shows more prompts.",
        "ui-modals",
    ),
    entry(
        "ui-modals-formats-note",
        "The save button writes into the folder under Export, else Documents. More in the help: Import formats.",
        "ui-modals",
    ),
    entry(
        "ui-modals-formats-obsidian",
        "Obsidian vault (folder)",
        "ui-modals",
    ),
    entry(
        "ui-modals-formats-save-example",
        "Save example ({ $file })",
        "ui-modals",
    ),
    entry(
        "ui-modals-formats-save-example-hint",
        "Saves the example file to a folder you choose.",
        "ui-modals",
    ),
    entry("ui-modals-found-anki-pkg", "Anki package", "ui-modals"),
    entry("ui-modals-found-anki-profile", "Anki profile", "ui-modals"),
    entry(
        "ui-modals-found-empty",
        "Nothing found here. Choose a file or folder below.",
        "ui-modals",
    ),
    entry(
        "ui-modals-found-heading",
        "Found on this computer",
        "ui-modals",
    ),
    entry(
        "ui-modals-found-line",
        "{ $name } · { $kind } · { $detail }",
        "ui-modals",
    ),
    entry(
        "ui-modals-found-note",
        "Nothing is read until you choose one; you see a preview first.",
        "ui-modals",
    ),
    entry("ui-modals-found-obsidian", "Obsidian vault", "ui-modals"),
    entry(
        "ui-modals-found-profile-line",
        "{ $name } ({ $kind }): { $detail }",
        "ui-modals",
    ),
    entry(
        "ui-modals-found-searching",
        "Looking for Obsidian vaults and Anki files…",
        "ui-modals",
    ),
    entry("ui-modals-found-use", "Use", "ui-modals"),
    entry("ui-modals-front", "Front", "ui-modals"),
    entry("ui-modals-import-add-cards", "Add cards", "ui-modals"),
    entry(
        "ui-modals-import-add-cards-hint",
        "Makes cards from the text.",
        "ui-modals",
    ),
    entry("ui-modals-import-as-file", "As the file says", "ui-modals"),
];
