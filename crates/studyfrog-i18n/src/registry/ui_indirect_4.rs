//! Indirect and plural UI registry entries, part 4 (EPIC-087).

use super::KeyEntry;
use crate::registry::entry;

/// Registry entries of indirect and plural UI strings, part 4.
pub const ENTRIES: &[KeyEntry] = &[
    entry(
        "library-table-select-all-a11y",
        "Select all rows",
        "ui-folders",
    ),
    entry(
        "library-table-select-row-a11y",
        "Select { $title }",
        "ui-folders",
    ),
    entry(
        "library-import-need-stack",
        "Open a stack first.",
        "ui-folders",
    ),
    entry(
        "library-import-need-text",
        "Write the text to make cards from first.",
        "ui-folders",
    ),
    entry(
        "library-import-need-file",
        "Choose the file to import first.",
        "ui-folders",
    ),
    entry("library-import-created", "{ $n ->", "ui-folders"),
    entry(
        "library-import-created-skipped",
        "{ $base } Skipped { $count }: { $list }",
        "ui-folders",
    ),
    entry(
        "library-import-create-failed",
        "Could not create the cards: { $error }",
        "ui-folders",
    ),
    entry(
        "library-browse-list-failed",
        "Could not list the items: { $error }",
        "ui-folders",
    ),
    entry(
        "library-browse-card-needs-both",
        "A card needs a front and a back.",
        "ui-folders",
    ),
    entry("library-browse-created", "Created.", "ui-folders"),
    entry(
        "library-browse-create-failed",
        "Could not create it: { $error }",
        "ui-folders",
    ),
    entry(
        "games-memory-card-face-down",
        "Card { $n }, face down",
        "ui-games",
    ),
    entry(
        "games-memory-card-matched",
        "Card { $n }, matched: { $text }",
        "ui-games",
    ),
    entry(
        "games-memory-card-face-up",
        "Card { $n }: { $text }",
        "ui-games",
    ),
    entry(
        "games-mock-no-model",
        "No model is selected, so the questions come from templates. Install a local model and select it in Agent settings to have it write them from your notes or slides.",
        "ui-games",
    ),
    entry(
        "games-mock-remote-not-allowed",
        "The selected model is remote and may not see your notes, so the questions come from templates. Allow it in Agent settings, or select a local model.",
        "ui-games",
    ),
    entry(
        "games-mock-need-stack",
        "Tick a stack in the What step, or open one in the library, then make its exam.",
        "ui-games",
    ),
    entry("games-mock-title-named", "Mock exam: { $name }", "ui-games"),
    entry("games-mock-title-inbox", "Mock exam: inbox", "ui-games"),
];
