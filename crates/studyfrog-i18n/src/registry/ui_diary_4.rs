//! Part 4 of the `ui-diary` entries of the key registry (EPIC-087).

use crate::registry::{KeyEntry, entry};

/// Slice 4 of `ui-diary` registry entries.
pub(super) const ENTRIES: &[KeyEntry] = &[
    entry(
        "diary-field-tags-hint",
        "e.g. exam-prep, evening",
        "ui-diary",
    ),
    entry("diary-field-tags-a11y", "Entry tags", "ui-diary"),
    entry(
        "diary-reflections-section",
        "Reflections & takeaways (Markdown)",
        "ui-diary",
    ),
    entry(
        "diary-reflections-hint",
        "What went well? What was challenging? What will you do next time?",
        "ui-diary",
    ),
    entry(
        "diary-reflections-a11y",
        "Diary reflection body",
        "ui-diary",
    ),
    entry(
        "diary-open-md-editor",
        "Open in Markdown editor",
        "ui-diary",
    ),
    entry(
        "diary-open-md-editor-a11y",
        "Open in full Markdown editor",
        "ui-diary",
    ),
    entry(
        "diary-delete-confirm-ask",
        "Delete this entry? It cannot be undone.",
        "ui-diary",
    ),
    entry("diary-delete-confirm", "Delete it", "ui-diary"),
    entry(
        "diary-delete-confirm-hint",
        "Deletes this diary entry for good.",
        "ui-diary",
    ),
    entry("diary-delete-confirm-a11y", "Confirm delete", "ui-diary"),
    entry("diary-delete-keep", "Keep it", "ui-diary"),
    entry(
        "diary-delete-keep-hint",
        "Keeps this diary entry.",
        "ui-diary",
    ),
    entry("diary-delete-entry", "Delete entry", "ui-diary"),
    entry(
        "diary-delete-entry-hint",
        "Asks you to confirm before this diary entry is deleted.",
        "ui-diary",
    ),
    entry("diary-delete-entry-a11y", "Delete diary entry", "ui-diary"),
    entry(
        "diary-ratings-section",
        "Self-assessment ratings",
        "ui-diary",
    ),
    entry(
        "diary-rate-standard-a11y",
        "Rate { $name } level { $desc }",
        "ui-diary",
    ),
    entry("diary-rating-clear", "Clear", "ui-diary"),
    entry("diary-rating-clear-hint", "Clears this rating.", "ui-diary"),
    entry(
        "diary-rating-clear-a11y",
        "Clear rating for { $name }",
        "ui-diary",
    ),
    entry(
        "diary-rate-custom-a11y",
        "Rate { $name } with { $label }",
        "ui-diary",
    ),
    entry(
        "diary-settings-home-heading",
        "Home screen reminder",
        "ui-diary",
    ),
    entry(
        "diary-settings-home-toggle",
        "Show quiet 'No diary entry yet today' hint on Home screen",
        "ui-diary",
    ),
    entry(
        "diary-settings-home-toggle-a11y",
        "Show quiet diary hint on Home screen",
        "ui-diary",
    ),
    entry(
        "diary-settings-standard-heading",
        "Standard rating scales",
        "ui-diary",
    ),
    entry(
        "diary-settings-standard-help",
        "Select which of the 13 standard self-assessment scales appear in the entry form.",
        "ui-diary",
    ),
    entry(
        "diary-settings-standard-toggle-a11y",
        "Toggle visibility for { $name }",
        "ui-diary",
    ),
    entry(
        "diary-settings-custom-heading",
        "User-defined custom scales",
        "ui-diary",
    ),
    entry(
        "diary-settings-custom-help",
        "Track personal factors like caffeine, environment, or physical posture.",
        "ui-diary",
    ),
    entry(
        "diary-settings-custom-empty",
        "No custom scales defined.",
        "ui-diary",
    ),
];
