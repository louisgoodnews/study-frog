//! The `ui-misc` entries of the key registry, part 5 (EPIC-087).

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-misc` area (part 5).
pub const ENTRIES: &[KeyEntry] = &[
    entry("ui-misc-cancel", "Cancel", "ui-misc"),
    entry(
        "ui-misc-cancel-hint",
        "Closes this without making the change.",
        "ui-misc",
    ),
    entry("ui-misc-help-frogscript", "FrogScript", "ui-misc"),
    entry(
        "ui-misc-help-frogscript-need-vault",
        "Open a vault to use the FrogScript reference.",
        "ui-misc",
    ),
    entry(
        "ui-misc-help-frogscript-ref",
        "FrogScript reference",
        "ui-misc",
    ),
    entry(
        "ui-misc-help-frogscript-ref-hint",
        "Opens the reference of FrogScript in ScriptStudio.",
        "ui-misc",
    ),
    entry("ui-misc-help-user-pages", "Your pages", "ui-misc"),
    entry(
        "ui-misc-help-user-need-vault",
        "Open a vault to keep your own pages.",
        "ui-misc",
    ),
    entry("ui-misc-help-new-page", "+ New page", "ui-misc"),
    entry("ui-misc-help-new-page-hint", "Adds a new page.", "ui-misc"),
    entry("ui-misc-help-ask-assistant", "Ask the assistant", "ui-misc"),
    entry(
        "ui-misc-help-ask-assistant-hint",
        "The assistant reads your pages (after you press Send) and proposes new pages or edits.",
        "ui-misc",
    ),
    entry("ui-misc-menu-history", "History", "ui-misc"),
    entry(
        "ui-misc-menu-history-empty",
        "Nothing yet: the places you visit are listed here.",
        "ui-misc",
    ),
    entry(
        "ui-misc-menu-history-hint",
        "Goes back to this place you visited.",
        "ui-misc",
    ),
    entry("ui-misc-menu-version", "StudyFrog { $version }", "ui-misc"),
    entry("ui-misc-menu-workspace", "Workspace", "ui-misc"),
    entry("ui-misc-menu-import-narrow", "Import...", "ui-misc"),
    entry("ui-misc-menu-appearance", "Appearance", "ui-misc"),
    entry("ui-misc-menu-close-vault", "Close vault", "ui-misc"),
    entry(
        "ui-misc-menu-close-vault-hint",
        "Closes the vault.",
        "ui-misc",
    ),
    entry("ui-misc-search-stack", "stack · { $title }", "ui-misc"),
    entry("ui-misc-search-stack-hint", "Opens this stack.", "ui-misc"),
    entry(
        "ui-misc-search-empty",
        "No items match \"{ $query }\".",
        "ui-misc",
    ),
    entry("ui-misc-search-item", "{ $kind } · { $title }", "ui-misc"),
    entry(
        "ui-misc-search-item-hint",
        "Opens this search result.",
        "ui-misc",
    ),
    entry(
        "ui-misc-search-pdf-page",
        "PDF · { $name } · page { $page }",
        "ui-misc",
    ),
    entry("ui-misc-search-pdf", "PDF · { $name }", "ui-misc"),
    entry(
        "ui-misc-search-pdf-hint",
        "Opens this PDF at the matching page.",
        "ui-misc",
    ),
    entry("ui-misc-search-create", "+ Create", "ui-misc"),
    entry(
        "ui-misc-search-create-hint",
        "Creates a new item.",
        "ui-misc",
    ),
    entry("ui-misc-search-import", "Import", "ui-misc"),
    entry("ui-misc-prompts-title", "Prompts", "ui-misc"),
    entry("ui-misc-run-loading", "Loading…", "ui-misc"),
    entry(
        "ui-misc-choice-pick-hint",
        "Picks this option (1 to 9 on the keyboard).",
        "ui-misc",
    ),
    entry(
        "ui-misc-choice-correct-picked",
        "{ $mark }{ $text } (correct, and you chose it)",
        "ui-misc",
    ),
];
