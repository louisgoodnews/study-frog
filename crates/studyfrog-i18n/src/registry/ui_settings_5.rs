//! Part 5 of the `ui-settings` entries of the key registry (EPIC-087). Generated from `locales/en`.

use crate::registry::{KeyEntry, entry};

/// Slice 5 of `ui-settings` registry entries.
pub(super) const ENTRIES: &[KeyEntry] = &[
    entry(
        "ui-settings-app-sample-primary",
        "The main action",
        "ui-settings",
    ),
    entry("ui-settings-app-sample-status", "a status", "ui-settings"),
    entry("ui-settings-app-sample-warning", "a warning", "ui-settings"),
    entry("ui-settings-app-sample-error", "an error", "ui-settings"),
    entry(
        "ui-settings-app-sample-progress-text",
        "40 % of the sample",
        "ui-settings",
    ),
    entry(
        "ui-settings-app-sample-progress-a11y",
        "Sample progress",
        "ui-settings",
    ),
    entry(
        "ui-settings-app-sample-weak",
        "Weak text for hints.",
        "ui-settings",
    ),
    entry(
        "ui-settings-app-defaults-btn",
        "Restore the default appearance",
        "ui-settings",
    ),
    entry(
        "ui-settings-app-defaults-hint",
        "Puts the colours, density and text size back to the defaults.",
        "ui-settings",
    ),
    entry("ui-settings-app-percent", "{ $percent } %", "ui-settings"),
    entry(
        "ui-settings-app-size-title",
        "Size and density",
        "ui-settings",
    ),
    entry(
        "ui-settings-app-interface-size",
        "Interface size",
        "ui-settings",
    ),
    entry("ui-settings-app-zoom-smaller", "Smaller", "ui-settings"),
    entry(
        "ui-settings-app-zoom-smaller-hint",
        "Makes the text smaller.",
        "ui-settings",
    ),
    entry("ui-settings-app-zoom-larger", "Larger", "ui-settings"),
    entry(
        "ui-settings-app-zoom-larger-hint",
        "Makes the text larger.",
        "ui-settings",
    ),
    entry("ui-settings-app-zoom-reset", "100 %", "ui-settings"),
    entry(
        "ui-settings-app-zoom-reset-hint",
        "Sets the zoom to 100 percent.",
        "ui-settings",
    ),
    entry(
        "ui-settings-app-zoom-note",
        "Everything gets larger or smaller. Ctrl and plus, Ctrl and minus and Ctrl and 0 do the same anywhere.",
        "ui-settings",
    ),
    entry("ui-settings-app-text-size", "Text size", "ui-settings"),
    entry(
        "ui-settings-app-text-size-note",
        "Only the text, on top of the interface size.",
        "ui-settings",
    ),
    entry("ui-settings-app-density", "Density", "ui-settings"),
    entry("ui-settings-app-density-compact", "Compact", "ui-settings"),
    entry(
        "ui-settings-app-density-comfortable",
        "Comfortable",
        "ui-settings",
    ),
    entry(
        "ui-settings-app-density-spacious",
        "Spacious",
        "ui-settings",
    ),
    entry(
        "ui-settings-app-startup-title",
        "Start-up and window",
        "ui-settings",
    ),
    entry(
        "ui-settings-app-startup-first",
        "Open this screen first",
        "ui-settings",
    ),
    entry("ui-settings-app-startup-home", "Home", "ui-settings"),
    entry("ui-settings-app-startup-library", "Library", "ui-settings"),
];
