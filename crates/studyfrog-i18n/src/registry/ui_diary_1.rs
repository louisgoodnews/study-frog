//! Part 1 of the `ui-diary` entries of the key registry (EPIC-087).

use crate::registry::{KeyEntry, entry};

/// Slice 1 of `ui-diary` registry entries.
pub(super) const ENTRIES: &[KeyEntry] = &[
    entry("diary-screen-title", "Diary", "ui-diary"),
    entry("diary-view-list", "List", "ui-diary"),
    entry(
        "diary-view-list-hint",
        "Shows the entries as a list.",
        "ui-diary",
    ),
    entry("diary-view-list-a11y", "Diary list view", "ui-diary"),
    entry("diary-view-calendar", "Month calendar", "ui-diary"),
    entry(
        "diary-view-calendar-hint",
        "Shows the entries in a month calendar.",
        "ui-diary",
    ),
    entry(
        "diary-view-calendar-a11y",
        "Diary month calendar view",
        "ui-diary",
    ),
    entry("diary-new-entry", "+ New entry", "ui-diary"),
    entry("diary-new-entry-hint", "Starts a new entry.", "ui-diary"),
    entry("diary-new-entry-a11y", "Create new diary entry", "ui-diary"),
    entry(
        "diary-home-hint-text",
        "No diary entry yet today",
        "ui-diary",
    ),
    entry(
        "diary-home-hint-dismiss-a11y",
        "Dismiss diary hint",
        "ui-diary",
    ),
    entry("diary-home-hint-write", "Write entry", "ui-diary"),
    entry(
        "diary-home-hint-write-a11y",
        "Write diary entry for today",
        "ui-diary",
    ),
    entry("diary-dismiss", "Dismiss", "ui-diary"),
    entry("diary-dismiss-hint", "Hides this message.", "ui-diary"),
    entry("diary-month-january", "January", "ui-diary"),
    entry("diary-month-february", "February", "ui-diary"),
    entry("diary-month-march", "March", "ui-diary"),
    entry("diary-month-april", "April", "ui-diary"),
    entry("diary-month-may", "May", "ui-diary"),
    entry("diary-month-june", "June", "ui-diary"),
    entry("diary-month-july", "July", "ui-diary"),
    entry("diary-month-august", "August", "ui-diary"),
    entry("diary-month-september", "September", "ui-diary"),
    entry("diary-month-october", "October", "ui-diary"),
    entry("diary-month-november", "November", "ui-diary"),
    entry("diary-month-december", "December", "ui-diary"),
    entry("diary-month-year", "{ $month } { $year }", "ui-diary"),
    entry("diary-weekday-mon", "Mon", "ui-diary"),
    entry("diary-weekday-tue", "Tue", "ui-diary"),
    entry("diary-weekday-wed", "Wed", "ui-diary"),
];
