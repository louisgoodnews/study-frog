//! Part 4 of the `ui-settings` entries of the key registry (EPIC-087). Generated from `locales/en`.

use crate::registry::{KeyEntry, entry};

/// Slice 4 of `ui-settings` registry entries.
pub(super) const ENTRIES: &[KeyEntry] = &[
    entry("ui-settings-fam-title", "Familiarity", "ui-settings"),
    entry(
        "ui-settings-fam-track-views",
        "Record how long I look at items",
        "ui-settings",
    ),
    entry(
        "ui-settings-fam-track-note",
        "Used to tell how familiar you are with an item. Only the time and the item are stored, on this computer, and they are part of backups.",
        "ui-settings",
    ),
    entry(
        "ui-settings-transfer-title",
        "Import and export",
        "ui-settings",
    ),
    entry(
        "ui-settings-transfer-note",
        "Write the library or a stack as JSON, CSV or Markdown, or read a file, an Anki package or an Obsidian vault, with a preview first.",
        "ui-settings",
    ),
    entry("ui-settings-transfer-export", "Export…", "ui-settings"),
    entry("ui-settings-transfer-import", "Import…", "ui-settings"),
    entry(
        "ui-settings-transfer-hint",
        "Opens the transfer dialog on this tab.",
        "ui-settings",
    ),
    entry(
        "ui-settings-answer-title",
        "Answer comparison",
        "ui-settings",
    ),
    entry(
        "ui-settings-answer-engine-auto",
        "Language model when installed",
        "ui-settings",
    ),
    entry(
        "ui-settings-answer-engine-words",
        "Word matching only",
        "ui-settings",
    ),
    entry(
        "ui-settings-answer-note",
        "A high match means similar wording or meaning, not that the facts are right.",
        "ui-settings",
    ),
    entry(
        "ui-settings-answer-reading-summary",
        "Reading suggestions: fast is under { $fast } % of the expected time, slow is over { $slow } %, answers under { $min } words are ignored.",
        "ui-settings",
    ),
    entry(
        "ui-settings-answer-reading-note",
        "Change reading_fast_percent, reading_slow_percent and reading_min_words in app.toml.",
        "ui-settings",
    ),
    entry(
        "ui-settings-app-accent-a11y",
        "Accent colour: { $name }",
        "ui-settings",
    ),
    entry(
        "ui-settings-app-colours-title",
        "Colours and motion",
        "ui-settings",
    ),
    entry(
        "ui-settings-app-accent-label",
        "Accent colour",
        "ui-settings",
    ),
    entry(
        "ui-settings-app-high-contrast",
        "High contrast",
        "ui-settings",
    ),
    entry(
        "ui-settings-app-high-contrast-hint",
        "Text and borders stand out more.",
        "ui-settings",
    ),
    entry(
        "ui-settings-app-reduce-motion",
        "Reduce motion",
        "ui-settings",
    ),
    entry(
        "ui-settings-app-reduce-motion-hint",
        "No fading or sliding.",
        "ui-settings",
    ),
    entry(
        "ui-settings-app-language-hint",
        "Shows the interface in { $name }.",
        "ui-settings",
    ),
    entry(
        "ui-settings-app-language-a11y",
        "Language: { $name }",
        "ui-settings",
    ),
    entry("ui-settings-app-sample-title", "Sample", "ui-settings"),
    entry("ui-settings-app-sample-heading", "A heading", "ui-settings"),
    entry(
        "ui-settings-app-sample-body",
        "Body text with a link:",
        "ui-settings",
    ),
    entry("ui-settings-app-sample-link", "a link", "ui-settings"),
    entry("ui-settings-app-sample-button", "A button", "ui-settings"),
    entry(
        "ui-settings-app-sample-button-hint",
        "A sample button, to show the look.",
        "ui-settings",
    ),
];
