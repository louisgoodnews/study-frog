//! Part 6 of the `ui-settings` entries of the key registry (EPIC-087). Generated from `locales/en`.

use crate::registry::{KeyEntry, entry};

/// Slice 6 of `ui-settings` registry entries.
pub(super) const ENTRIES: &[KeyEntry] = &[
    entry(
        "ui-settings-app-startup-last",
        "The screen I used last",
        "ui-settings",
    ),
    entry(
        "ui-settings-app-startup-screen-a11y",
        "Start screen",
        "ui-settings",
    ),
    entry(
        "ui-settings-app-startup-sidebar",
        "Start with the sidebar folded away",
        "ui-settings",
    ),
    entry(
        "ui-settings-app-startup-zen",
        "Zen mode during rehearsal and exam runs",
        "ui-settings",
    ),
    entry(
        "ui-settings-app-startup-remember",
        "Remember the window's size and place",
        "ui-settings",
    ),
    entry(
        "ui-settings-app-startup-remember-note",
        "Some desktops do not tell the place of a window; then only its size is remembered.",
        "ui-settings",
    ),
    entry("ui-settings-app-theme-dark", "Dark", "ui-settings"),
    entry("ui-settings-app-theme-light", "Light", "ui-settings"),
    entry(
        "ui-settings-app-theme-system",
        "Follow system",
        "ui-settings",
    ),
    entry("ui-settings-app-theme", "Theme", "ui-settings"),
    entry(
        "ui-settings-app-theme-note",
        "Follow system uses the theme of your desktop and changes with it while StudyFrog is open.",
        "ui-settings",
    ),
    entry(
        "ui-settings-choice-all-or-nothing",
        "All or nothing",
        "ui-settings",
    ),
    entry(
        "ui-settings-choice-all-or-nothing-hint",
        "Full credit only when the chosen options are exactly the correct ones. Anything else earns nothing.",
        "ui-settings",
    ),
    entry(
        "ui-settings-choice-zapechelnyuk",
        "Zapechelnyuk",
        "ui-settings",
    ),
    entry(
        "ui-settings-choice-zapechelnyuk-hint",
        "Zapechelnyuk (2015): a choice earns 1/k of the credit when at least one chosen option is correct, k being the number of options chosen. Choosing more options dilutes the credit.",
        "ui-settings",
    ),
    entry(
        "ui-settings-choice-count-partial",
        "Count-based partial",
        "ui-settings",
    ),
    entry(
        "ui-settings-choice-count-partial-hint",
        "Correct options chosen minus wrong options chosen, divided by the number of correct options. Never below zero.",
        "ui-settings",
    ),
    entry(
        "ui-settings-choice-heading",
        "Choice questions earn credit by:",
        "ui-settings",
    ),
    entry(
        "ui-settings-files-app-home",
        "Application home",
        "ui-settings",
    ),
    entry(
        "ui-settings-files-settings-keys",
        "Settings and keys",
        "ui-settings",
    ),
    entry(
        "ui-settings-files-language-models",
        "Language models",
        "ui-settings",
    ),
    entry("ui-settings-files-logs", "Logs", "ui-settings"),
    entry("ui-settings-files-text-log", "Text log", "ui-settings"),
    entry("ui-settings-files-json-log", "JSON log", "ui-settings"),
    entry(
        "ui-settings-files-title",
        "Application files",
        "ui-settings",
    ),
    entry(
        "ui-settings-files-no-home",
        "No home directory is known.",
        "ui-settings",
    ),
    entry(
        "ui-settings-files-open-logs",
        "Open logs folder",
        "ui-settings",
    ),
    entry(
        "ui-settings-files-open-logs-hint",
        "Show the logs folder in the file manager",
        "ui-settings",
    ),
    entry(
        "ui-settings-files-cli-note",
        "Read the log in a terminal with `studyfrog logs --tail 50 [--follow] [--json]`.",
        "ui-settings",
    ),
];
