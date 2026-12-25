//! Part 5 of the `ui-diary` entries of the key registry (EPIC-087).

use crate::registry::{KeyEntry, entry};

/// Slice 5 of `ui-diary` registry entries.
pub(super) const ENTRIES: &[KeyEntry] = &[
    entry("diary-settings-custom-remove", "Remove", "ui-diary"),
    entry(
        "diary-settings-custom-remove-hint",
        "Removes this rating scale; past entries keep their ratings.",
        "ui-diary",
    ),
    entry(
        "diary-settings-custom-remove-a11y",
        "Remove custom scale { $name }",
        "ui-diary",
    ),
    entry("diary-custom-add-heading", "Add custom scale", "ui-diary"),
    entry("diary-custom-id-label", "ID:", "ui-diary"),
    entry("diary-custom-id-hint", "e.g. caffeine", "ui-diary"),
    entry(
        "diary-custom-id-a11y",
        "Custom scale identifier",
        "ui-diary",
    ),
    entry("diary-custom-name-label", "Name:", "ui-diary"),
    entry("diary-custom-name-hint", "e.g. Caffeine intake", "ui-diary"),
    entry(
        "diary-custom-name-a11y",
        "Custom scale display name",
        "ui-diary",
    ),
    entry("diary-custom-prompt-label", "Prompt:", "ui-diary"),
    entry("diary-custom-prompt-hint", "Question asked", "ui-diary"),
    entry(
        "diary-custom-prompt-a11y",
        "Custom scale question prompt",
        "ui-diary",
    ),
    entry("diary-custom-add-btn", "+ Add scale", "ui-diary"),
    entry(
        "diary-custom-add-btn-hint",
        "Adds a rating scale.",
        "ui-diary",
    ),
    entry(
        "diary-prompt-heading",
        "Log your session in the diary?",
        "ui-diary",
    ),
    entry("diary-prompt-meta-date", "Date: { $date }", "ui-diary"),
    entry(
        "diary-prompt-meta-duration",
        "Duration: { $minutes } min",
        "ui-diary",
    ),
    entry("diary-prompt-meta-run", "Run: { $run }", "ui-diary"),
    entry("diary-prompt-meta-stack", "Stack: { $stacks }", "ui-diary"),
    entry(
        "diary-prompt-meta-items",
        "{ $count } items reviewed",
        "ui-diary",
    ),
    entry("diary-prompt-saved", "Session logged in diary.", "ui-diary"),
    entry(
        "diary-prompt-rate-a11y",
        "Rate { $name } level { $level }",
        "ui-diary",
    ),
    entry("diary-prompt-clear-a11y", "Clear rating", "ui-diary"),
    entry("diary-prompt-reflection-label", "Reflection:", "ui-diary"),
    entry(
        "diary-prompt-reflection-hint",
        "Quick reflections or takeaways...",
        "ui-diary",
    ),
    entry("diary-prompt-reflection-a11y", "Reflection", "ui-diary"),
    entry("diary-prompt-save", "Save entry (Enter)", "ui-diary"),
    entry(
        "diary-prompt-save-hint",
        "Saves this diary entry (Enter).",
        "ui-diary",
    ),
    entry("diary-prompt-more", "More details...", "ui-diary"),
    entry("diary-prompt-more-hint", "Shows more details.", "ui-diary"),
    entry("diary-prompt-skip", "Skip (Esc)", "ui-diary"),
    entry(
        "diary-prompt-skip-hint",
        "Ends this step without saving (Esc).",
        "ui-diary",
    ),
];
