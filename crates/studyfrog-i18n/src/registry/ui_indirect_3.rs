//! Indirect and plural UI registry entries, part 3 (EPIC-087).

use super::KeyEntry;
use crate::registry::entry;

/// Registry entries of indirect and plural UI strings, part 3.
pub const ENTRIES: &[KeyEntry] = &[
    entry(
        "ui-editor-choice-refuse-single",
        "Single choice needs exactly one correct option. Nothing was saved.",
        "ui-editor",
    ),
    entry(
        "ui-editor-choice-refuse-multiple",
        "Multiple select needs two or more correct options. Nothing was saved.",
        "ui-editor",
    ),
    entry(
        "ui-editor-choice-refuse-error",
        "{ $error }. Nothing was saved.",
        "ui-editor",
    ),
    entry("ui-editor-md-resize-a11y", "Resize { $name }", "ui-editor"),
    entry("ui-editor-occlusion-canvas-a11y", "{ $n ->", "ui-editor"),
    entry(
        "ui-editor-occlusion-state-hidden",
        "hidden and marked",
        "ui-editor",
    ),
    entry(
        "ui-editor-occlusion-state-uncovered",
        "uncovered",
        "ui-editor",
    ),
    entry("ui-editor-occlusion-run-a11y", "{ $n ->", "ui-editor"),
    entry(
        "ui-editor-preview-pdf-label",
        "PDF: { $name }, page { $page }",
        "ui-editor",
    ),
    entry(
        "ui-editor-preview-open-wiki",
        "Open \"{ $target }\"",
        "ui-editor",
    ),
    entry(
        "ui-editor-preview-open-pdf",
        "Open { $path }, page { $page }",
        "ui-editor",
    ),
    entry(
        "ui-editor-leave-saved-title",
        "Saved { $title }",
        "ui-editor",
    ),
    entry("ui-editor-leave-saved-detail", "{ $n ->", "ui-editor"),
    entry(
        "ui-editor-extract-synced-undo",
        "Synced the inline cards: { $created } new, { $updated } updated. Undo is in the Library.",
        "ui-editor",
    ),
    entry(
        "ui-editor-extract-sync-failed",
        "Could not sync: { $error }",
        "ui-editor",
    ),
    entry(
        "ui-editor-occlusion-need-stack",
        "Choose the stack for it first (Stack, above).",
        "ui-editor",
    ),
    entry(
        "ui-editor-occlusion-made",
        "Made { $title }: draw its masks on the picture.",
        "ui-editor",
    ),
    entry(
        "ui-editor-occlusion-make-failed",
        "Could not make the card: { $error }",
        "ui-editor",
    ),
    entry("library-search-titles", "Search titles", "ui-folders"),
    entry(
        "library-search-choice-selected",
        "{ $label }: { $value }",
        "ui-folders",
    ),
];
