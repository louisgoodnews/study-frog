//! Part 02 of the `ui-modals` entries of the key registry (EPIC-087).

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-modals` area (part 02).
pub(super) const ENTRIES: &[KeyEntry] = &[
    entry("ui-modals-complexity-dismiss", "Dismiss", "ui-modals"),
    entry(
        "ui-modals-complexity-dismiss-hint",
        "Hides this complexity hint for the current draft.",
        "ui-modals",
    ),
    entry("ui-modals-create-another", "Create another", "ui-modals"),
    entry(
        "ui-modals-create-body-hint",
        "Markdown is supported",
        "ui-modals",
    ),
    entry("ui-modals-create-busy", "Creating…", "ui-modals"),
    entry("ui-modals-create-desc", "Description", "ui-modals"),
    entry(
        "ui-modals-create-desc-hint",
        "What is in this stack (optional)",
        "ui-modals",
    ),
    entry(
        "ui-modals-create-front-hint",
        "The question or prompt",
        "ui-modals",
    ),
    entry(
        "ui-modals-create-mark-stack",
        "Mark as stack folder",
        "ui-modals",
    ),
    entry("ui-modals-create-more-fields", "More fields", "ui-modals"),
    entry(
        "ui-modals-create-prompt-hint",
        "The question to answer",
        "ui-modals",
    ),
    entry("ui-modals-create-submit", "Create", "ui-modals"),
    entry(
        "ui-modals-create-submit-hint",
        "Creates the item with what you entered.",
        "ui-modals",
    ),
    entry("ui-modals-create-title", "Create an item", "ui-modals"),
    entry(
        "ui-modals-create-title-opt-hint",
        "Title (optional: taken from the text)",
        "ui-modals",
    ),
    entry("ui-modals-create-type-a11y", "Type of item", "ui-modals"),
    entry(
        "ui-modals-csv-ask-fix",
        "Ask the assistant to fix these",
        "ui-modals",
    ),
    entry(
        "ui-modals-csv-ask-fix-hint",
        "Shows the message first; it is sent only when you press Send.",
        "ui-modals",
    ),
    entry("ui-modals-csv-col-also-in", "Also in", "ui-modals"),
    entry("ui-modals-csv-col-kind", "Kind", "ui-modals"),
    entry("ui-modals-csv-col-mapping", "Column Mapping:", "ui-modals"),
    entry("ui-modals-csv-col-none", "(none)", "ui-modals"),
    entry(
        "ui-modals-csv-copy-ai",
        "Copy the problems for the AI",
        "ui-modals",
    ),
    entry(
        "ui-modals-csv-copy-ai-hint",
        "Copies the problems found, to paste into the assistant.",
        "ui-modals",
    ),
    entry("ui-modals-csv-delim-bar", "Bar", "ui-modals"),
    entry("ui-modals-csv-delim-comma", "Comma", "ui-modals"),
    entry("ui-modals-csv-delim-other", "Other", "ui-modals"),
    entry("ui-modals-csv-delim-semicolon", "Semicolon", "ui-modals"),
    entry("ui-modals-csv-delim-tab", "Tab", "ui-modals"),
    entry("ui-modals-csv-delimiter", "Delimiter", "ui-modals"),
];
