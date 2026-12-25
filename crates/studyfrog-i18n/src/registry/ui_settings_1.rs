//! Part 1 of the `ui-settings` entries of the key registry (EPIC-087). Generated from `locales/en`.

use crate::registry::{KeyEntry, entry};

/// Slice 1 of `ui-settings` registry entries.
pub(super) const ENTRIES: &[KeyEntry] = &[
    entry(
        "ui-settings-contrast-title",
        "Contrastive drill",
        "ui-settings",
    ),
    entry("ui-settings-contrast-loading", "Loading…", "ui-settings"),
    entry(
        "ui-settings-contrast-match-prompt",
        "Match each prompt with its answer, then compare them side by side.",
        "ui-settings",
    ),
    entry(
        "ui-settings-contrast-check",
        "Check the matches",
        "ui-settings",
    ),
    entry(
        "ui-settings-contrast-check-hint",
        "Checks which items match the filter.",
        "ui-settings",
    ),
    entry(
        "ui-settings-contrast-close",
        "Close the drill",
        "ui-settings",
    ),
    entry(
        "ui-settings-contrast-close-hint",
        "Closes the drill.",
        "ui-settings",
    ),
    entry(
        "ui-settings-contrast-its-answer",
        "Its answer:",
        "ui-settings",
    ),
    entry(
        "ui-settings-contrast-answer-a11y",
        "Answer { $letter } for { $prompt }",
        "ui-settings",
    ),
    entry("ui-settings-contrast-right", "Right", "ui-settings"),
    entry(
        "ui-settings-contrast-not-this",
        "Not this one",
        "ui-settings",
    ),
    entry(
        "ui-settings-contrast-only-here",
        "Only here: { $words }",
        "ui-settings",
    ),
    entry(
        "ui-settings-contrast-distinction-prompt",
        "What is the key difference that distinguishes them?",
        "ui-settings",
    ),
    entry(
        "ui-settings-contrast-target-hints",
        "Add it as a hint to each item",
        "ui-settings",
    ),
    entry(
        "ui-settings-contrast-target-note",
        "Create or update a comparison note",
        "ui-settings",
    ),
    entry(
        "ui-settings-contrast-keep",
        "Keep the distinction",
        "ui-settings",
    ),
    entry(
        "ui-settings-contrast-keep-hint",
        "Keeps both, as separate items.",
        "ui-settings",
    ),
    entry("ui-settings-home-due-now", "Due now", "ui-settings"),
    entry(
        "ui-settings-home-due-summary",
        "{ $due } due for review, { $new } new",
        "ui-settings",
    ),
    entry(
        "ui-settings-home-caught-up",
        "You are all caught up.",
        "ui-settings",
    ),
    entry(
        "ui-settings-home-new-waiting",
        "Nothing is overdue. { $count } new items are waiting to be learned.",
        "ui-settings",
    ),
    entry(
        "ui-settings-home-open-item-hint",
        "Opens this item.",
        "ui-settings",
    ),
    entry(
        "ui-settings-home-nothing-waiting",
        "Nothing is waiting in any stack.",
        "ui-settings",
    ),
    entry("ui-settings-home-pill-due", "{ $count } due", "ui-settings"),
    entry("ui-settings-home-pill-new", "{ $count } new", "ui-settings"),
    entry(
        "ui-settings-home-rehearse-a11y",
        "Rehearse { $title }",
        "ui-settings",
    ),
    entry("ui-settings-home-rehearse", "Rehearse", "ui-settings"),
    entry(
        "ui-settings-home-rehearse-hint",
        "Starts a rehearsal.",
        "ui-settings",
    ),
    entry(
        "ui-settings-home-greeting-morning",
        "Good morning",
        "ui-settings",
    ),
];
