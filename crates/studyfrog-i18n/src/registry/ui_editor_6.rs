//! The `ui-editor` entries of the key registry, part 6 (EPIC-087). Generated from `locales/en`.

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-editor` area (part 6).
pub const ENTRIES: &[KeyEntry] = &[
    entry(
        "ui-editor-md-tool-strike-hint",
        "Strikethrough",
        "ui-editor",
    ),
    entry("ui-editor-md-tool-code", "<>", "ui-editor"),
    entry("ui-editor-md-tool-code-hint", "Code", "ui-editor"),
    entry("ui-editor-md-tool-heading", "H", "ui-editor"),
    entry("ui-editor-md-tool-heading-hint", "Heading", "ui-editor"),
    entry("ui-editor-md-tool-bullet", "List", "ui-editor"),
    entry("ui-editor-md-tool-bullet-hint", "Bullet list", "ui-editor"),
    entry("ui-editor-md-tool-numbered", "1.", "ui-editor"),
    entry(
        "ui-editor-md-tool-numbered-hint",
        "Numbered list",
        "ui-editor",
    ),
    entry("ui-editor-md-tool-quote", "Quote", "ui-editor"),
    entry("ui-editor-md-tool-quote-hint", "Quote", "ui-editor"),
    entry("ui-editor-md-tool-link", "Link", "ui-editor"),
    entry("ui-editor-md-tool-link-hint", "Link", "ui-editor"),
    entry("ui-editor-md-tool-wikilink", "[[ ]]", "ui-editor"),
    entry(
        "ui-editor-md-tool-wikilink-hint",
        "Link to a note",
        "ui-editor",
    ),
    entry("ui-editor-md-tool-table", "Table", "ui-editor"),
    entry("ui-editor-md-tool-table-hint", "Table", "ui-editor"),
    entry("ui-editor-md-tool-rule", "---", "ui-editor"),
    entry("ui-editor-md-tool-rule-hint", "Rule", "ui-editor"),
    entry("ui-editor-md-tool-cloze", "[...]", "ui-editor"),
    entry(
        "ui-editor-md-tool-cloze-hint",
        "Cloze: hide the selection as a gap (Ctrl+Shift+C; with Alt the same number)",
        "ui-editor",
    ),
    entry("ui-editor-md-mode-write", "Write", "ui-editor"),
    entry("ui-editor-md-mode-preview", "Preview", "ui-editor"),
    entry(
        "ui-editor-md-mode-a11y",
        "{ $name }: { $mode }",
        "ui-editor",
    ),
    entry("ui-editor-md-mode-split", "Preview below", "ui-editor"),
    entry(
        "ui-editor-md-mode-split-hint",
        "Shows the rendering under the text. The text keeps its reading width.",
        "ui-editor",
    ),
    entry(
        "ui-editor-md-mode-split-a11y",
        "{ $name }: preview below",
        "ui-editor",
    ),
    entry(
        "ui-editor-md-tool-a11y",
        "{ $tip } in { $name }",
        "ui-editor",
    ),
    entry("ui-editor-md-colour", "Colour", "ui-editor"),
    entry(
        "ui-editor-md-colour-item-hint",
        "Colours the selected text with this colour.",
        "ui-editor",
    ),
    entry(
        "ui-editor-md-colour-a11y",
        "Text colour { $colour } in { $name }",
        "ui-editor",
    ),
    entry(
        "ui-editor-md-colour-hint",
        "Colour the selected text",
        "ui-editor",
    ),
];
