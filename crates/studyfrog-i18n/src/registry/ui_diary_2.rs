//! Part 2 of the `ui-diary` entries of the key registry (EPIC-087).

use crate::registry::{KeyEntry, entry};

/// Slice 2 of `ui-diary` registry entries.
pub(super) const ENTRIES: &[KeyEntry] = &[
    entry("diary-weekday-thu", "Thu", "ui-diary"),
    entry("diary-weekday-fri", "Fri", "ui-diary"),
    entry("diary-weekday-sat", "Sat", "ui-diary"),
    entry("diary-weekday-sun", "Sun", "ui-diary"),
    entry(
        "diary-cal-prev-hint",
        "Goes to the month before this one.",
        "ui-diary",
    ),
    entry("diary-cal-prev-a11y", "Previous month", "ui-diary"),
    entry(
        "diary-cal-next-hint",
        "Goes to the month after this one.",
        "ui-diary",
    ),
    entry("diary-cal-next-a11y", "Next month", "ui-diary"),
    entry(
        "diary-cal-day-a11y",
        "Select date { $date } with { $count } entries",
        "ui-diary",
    ),
    entry(
        "diary-cal-day-hint",
        "Opens this day, to read or write its diary entry.",
        "ui-diary",
    ),
    entry(
        "diary-day-entries-heading",
        "Entries for { $date }",
        "ui-diary",
    ),
    entry(
        "diary-day-write-btn",
        "+ Write entry for this day",
        "ui-diary",
    ),
    entry(
        "diary-day-write-hint",
        "Starts a diary entry for this day.",
        "ui-diary",
    ),
    entry(
        "diary-day-write-a11y",
        "Write entry for { $date }",
        "ui-diary",
    ),
    entry(
        "diary-day-entries-empty",
        "No diary entries recorded for { $date }.",
        "ui-diary",
    ),
    entry("diary-minutes-badge", "{ $minutes } min", "ui-diary"),
    entry("diary-open-in-editor", "Open in Editor", "ui-diary"),
    entry(
        "diary-open-in-editor-hint",
        "Opens this in the Markdown editor.",
        "ui-diary",
    ),
    entry(
        "diary-open-in-editor-a11y",
        "Open { $title } in Editor",
        "ui-diary",
    ),
    entry("diary-edit", "Edit", "ui-diary"),
    entry("diary-edit-hint", "Opens this for editing.", "ui-diary"),
    entry("diary-edit-a11y", "Edit { $title }", "ui-diary"),
    entry(
        "diary-list-empty",
        "No diary entries match the filter.",
        "ui-diary",
    ),
    entry("diary-clear-filters", "Clear filters", "ui-diary"),
    entry(
        "diary-clear-filters-hint",
        "Removes every filter.",
        "ui-diary",
    ),
    entry(
        "diary-list-open-a11y",
        "Open { $title } in Markdown editor",
        "ui-diary",
    ),
    entry(
        "diary-filter-search-hint",
        "Search reflections or tags...",
        "ui-diary",
    ),
    entry(
        "diary-filter-search-a11y",
        "Search reflections or tags",
        "ui-diary",
    ),
    entry("diary-filter-stack-label", "Stack:", "ui-diary"),
    entry("diary-filter-stack-all", "All", "ui-diary"),
    entry(
        "diary-filter-stack-all-hint",
        "Shows the entries of every stack.",
        "ui-diary",
    ),
];
