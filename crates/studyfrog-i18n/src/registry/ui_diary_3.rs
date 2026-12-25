//! Part 3 of the `ui-diary` entries of the key registry (EPIC-087).

use crate::registry::{KeyEntry, entry};

/// Slice 3 of `ui-diary` registry entries.
pub(super) const ENTRIES: &[KeyEntry] = &[
    entry("diary-filter-stack-all-a11y", "All stacks", "ui-diary"),
    entry(
        "diary-filter-stack-item-hint",
        "Shows the entries of { $title }.",
        "ui-diary",
    ),
    entry(
        "diary-filter-stack-item-a11y",
        "Filter by { $title }",
        "ui-diary",
    ),
    entry("diary-filter-stack-a11y", "Filter by stack", "ui-diary"),
    entry("diary-filter-rating-label", "Rating:", "ui-diary"),
    entry("diary-filter-scale-any", "Any scale", "ui-diary"),
    entry(
        "diary-filter-scale-any-hint",
        "Shows the entries with any rating scale.",
        "ui-diary",
    ),
    entry(
        "diary-filter-scale-item-hint",
        "Shows the entries rated on { $scale }.",
        "ui-diary",
    ),
    entry(
        "diary-filter-scale-item-a11y",
        "Filter scale { $scale }",
        "ui-diary",
    ),
    entry(
        "diary-filter-scale-a11y",
        "Filter by rating scale",
        "ui-diary",
    ),
    entry("diary-filter-min-score-label", "Min score:", "ui-diary"),
    entry(
        "diary-filter-min-score-hint",
        "Shows the entries scoring { $score } or more.",
        "ui-diary",
    ),
    entry(
        "diary-filter-min-score-a11y",
        "Minimum score of { $score }",
        "ui-diary",
    ),
    entry(
        "diary-editor-edit-title",
        "Edit Diary: { $date }",
        "ui-diary",
    ),
    entry(
        "diary-editor-new-title",
        "New Diary Entry: { $date }",
        "ui-diary",
    ),
    entry("diary-cancel", "Cancel", "ui-diary"),
    entry(
        "diary-cancel-hint",
        "Closes this without making the change.",
        "ui-diary",
    ),
    entry(
        "diary-cancel-a11y",
        "Cancel editing diary entry",
        "ui-diary",
    ),
    entry("diary-save-entry", "Save entry", "ui-diary"),
    entry(
        "diary-save-entry-hint",
        "Saves this diary entry.",
        "ui-diary",
    ),
    entry("diary-save-entry-a11y", "Save diary entry", "ui-diary"),
    entry("diary-field-title", "Title:", "ui-diary"),
    entry("diary-default-title-hint", "Diary: { $date }", "ui-diary"),
    entry("diary-field-title-a11y", "Entry title", "ui-diary"),
    entry("diary-field-minutes", "Study minutes:", "ui-diary"),
    entry("diary-field-minutes-hint", "e.g. 45", "ui-diary"),
    entry("diary-field-minutes-a11y", "Study minutes", "ui-diary"),
    entry("diary-field-stacks", "Linked stacks:", "ui-diary"),
    entry(
        "diary-field-stacks-hint",
        "e.g. biochem/metabolism, anatomy",
        "ui-diary",
    ),
    entry("diary-field-stacks-a11y", "Linked stacks", "ui-diary"),
    entry("diary-field-tags", "Tags:", "ui-diary"),
];
