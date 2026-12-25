//! The `ui-calendar` homework entries of the key registry, part 1 (EPIC-087).

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-calendar` homework area, part 1.
pub const ENTRIES: &[KeyEntry] = &[
    entry(
        "calendar-homework-unnamed-subject",
        "Unnamed subject",
        "calendar",
    ),
    entry("calendar-homework-subject-label", "Subject:", "calendar"),
    entry("calendar-homework-all", "All", "calendar"),
    entry(
        "calendar-homework-all-hint",
        "Shows the homework of every subject.",
        "calendar",
    ),
    entry(
        "calendar-homework-subject-hint",
        "Shows only the homework of this subject.",
        "calendar",
    ),
    entry(
        "calendar-homework-no-subjects",
        "No subjects yet: give an item a stack.",
        "calendar",
    ),
    entry("calendar-homework-loading", "Loading homework…", "calendar"),
    entry("calendar-homework-empty", "Nothing here yet.", "calendar"),
    entry(
        "calendar-homework-about-estimate",
        "About { $estimate }",
        "calendar",
    ),
    entry(
        "calendar-homework-steps-done",
        "{ $done } of { $total } steps done",
        "calendar",
    ),
    entry(
        "calendar-homework-advance-hint",
        "Moves this item to its next status.",
        "calendar",
    ),
    entry(
        "calendar-homework-form-checklist",
        "Checklist (one step per line)",
        "calendar",
    ),
    entry("calendar-homework-form-notes", "Notes", "calendar"),
    entry(
        "calendar-homework-form-save-hint",
        "Saves this homework item.",
        "calendar",
    ),
    entry(
        "calendar-homework-form-delete-ask",
        "Delete item",
        "calendar",
    ),
    entry(
        "calendar-homework-form-delete-ask-hint",
        "Asks you to confirm before this item is deleted.",
        "calendar",
    ),
    entry(
        "calendar-homework-form-delete-confirm-text",
        "Delete this item? It cannot be undone.",
        "calendar",
    ),
    entry(
        "calendar-homework-form-delete-confirm",
        "Delete it",
        "calendar",
    ),
    entry(
        "calendar-homework-form-delete-confirm-hint",
        "Deletes this homework item for good.",
        "calendar",
    ),
    entry("calendar-homework-form-keep", "Keep it", "calendar"),
    entry(
        "calendar-homework-form-keep-hint",
        "Keeps this item.",
        "calendar",
    ),
    entry("calendar-homework-priority-low", "Low", "calendar"),
    entry("calendar-homework-priority-medium", "Medium", "calendar"),
    entry("calendar-homework-priority-high", "High", "calendar"),
];
