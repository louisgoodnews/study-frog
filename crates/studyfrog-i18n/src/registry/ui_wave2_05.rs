//! Wave 2 key registry entries, part 5: editor macro help strings.

use super::KeyEntry;
use crate::registry::entry;

/// Wave 2 registry entries, part 5.
pub const ENTRIES: &[KeyEntry] = &[
    entry(
        "ui-editor-macro-table-help",
        "A table: columns by body rows",
        "ui-editor",
    ),
    entry(
        "ui-editor-macro-toc-help",
        "The table of contents of the note",
        "ui-editor",
    ),
    entry(
        "ui-editor-macro-code-help",
        "A code block, with a language",
        "ui-editor",
    ),
    entry("ui-editor-macro-quote-help", "A quotation", "ui-editor"),
    entry(
        "ui-editor-macro-image-help",
        "Choose a picture to add",
        "ui-editor",
    ),
    entry("ui-editor-macro-color-help", "Coloured text", "ui-editor"),
    entry(
        "ui-editor-macro-rule-help",
        "Horizontal dividing rule (---)",
        "ui-editor",
    ),
    entry(
        "ui-editor-macro-header-help",
        "Section heading with level",
        "ui-editor",
    ),
    entry("ui-editor-macro-h-help", "Shorthand heading", "ui-editor"),
    entry(
        "ui-editor-macro-arrow-right-help",
        "Right arrow (->)",
        "ui-editor",
    ),
    entry(
        "ui-editor-macro-arrow-right-short-help",
        "Right arrow shorthand",
        "ui-editor",
    ),
    entry(
        "ui-editor-macro-arrow-left-help",
        "Left arrow (<-)",
        "ui-editor",
    ),
    entry(
        "ui-editor-macro-arrow-left-short-help",
        "Left arrow shorthand",
        "ui-editor",
    ),
    entry(
        "ui-editor-macro-hide-help",
        "Hidden answer drawer",
        "ui-editor",
    ),
    entry(
        "ui-editor-macro-spoiler-help",
        "Collapsible spoiler",
        "ui-editor",
    ),
    entry(
        "ui-editor-macro-panel-help",
        "Callout note or warning block",
        "ui-editor",
    ),
    entry("ui-editor-macro-callout-help", "Callout block", "ui-editor"),
    entry(
        "ui-editor-macro-link-help",
        "Markdown link template",
        "ui-editor",
    ),
    entry(
        "ui-editor-macro-bold-help",
        "Bold text (**text**)",
        "ui-editor",
    ),
    entry("ui-editor-macro-b-help", "Bold text shorthand", "ui-editor"),
    entry(
        "ui-editor-macro-italic-help",
        "Italic text (*text*)",
        "ui-editor",
    ),
    entry(
        "ui-editor-macro-i-help",
        "Italic text shorthand",
        "ui-editor",
    ),
    entry(
        "ui-editor-macro-graph-help",
        "Mermaid flowchart diagram template",
        "ui-editor",
    ),
];
