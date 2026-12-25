//! The `ui-calendar` reviews and side panel entries of the key registry (EPIC-087).

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-calendar` reviews and side panel areas.
pub const ENTRIES: &[KeyEntry] = &[
    entry("calendar-reviews-inbox", "Inbox", "calendar"),
    entry(
        "calendar-reviews-line",
        "{ $title }: { $due } of { $total } due",
        "calendar",
    ),
    entry(
        "calendar-reviews-chip-name",
        "Planned reviews, { $line }",
        "calendar",
    ),
    entry(
        "calendar-reviews-drop-hint",
        "Drop on a day to move { $line }",
        "calendar",
    ),
    entry(
        "calendar-reviews-rehearse-stack",
        "Rehearse stack",
        "calendar",
    ),
    entry(
        "calendar-reviews-rehearse-stack-hint",
        "Starts a rehearsal of this stack.",
        "calendar",
    ),
    entry(
        "calendar-reviews-move-other",
        "Move to another day…",
        "calendar",
    ),
    entry(
        "calendar-reviews-move-other-hint",
        "Moves these reviews to another day you choose.",
        "calendar",
    ),
    entry(
        "calendar-reviews-rehearse",
        "Rehearse { $title }",
        "calendar",
    ),
    entry(
        "calendar-reviews-rehearse-hint",
        "Starts a rehearsal of this item.",
        "calendar",
    ),
    entry("calendar-reviews-open", "Open { $title }", "calendar"),
    entry(
        "calendar-reviews-open-hint",
        "Opens the item this review is for.",
        "calendar",
    ),
    entry(
        "calendar-reviews-move-item",
        "Move { $title } reviews…",
        "calendar",
    ),
    entry(
        "calendar-reviews-move-item-hint",
        "Moves the reviews of this item to another day.",
        "calendar",
    ),
    entry("calendar-reviews-move-to", "Move reviews to", "calendar"),
    entry("calendar-reviews-move", "Move", "calendar"),
    entry(
        "calendar-reviews-move-hint",
        "Moves this to another place.",
        "calendar",
    ),
    entry("calendar-reviews-cancel-move", "Cancel move", "calendar"),
    entry(
        "calendar-reviews-cancel-move-hint",
        "Cancels the move.",
        "calendar",
    ),
    entry(
        "calendar-reviews-show",
        "Show the reviews the schedule plans",
        "calendar",
    ),
    entry("calendar-reviews-undo", "Undo last move", "calendar"),
    entry(
        "calendar-reviews-undo-hint",
        "Moves the reviews back to where they were.",
        "calendar",
    ),
    entry(
        "calendar-reviews-none",
        "No reviews planned for this day.",
        "calendar",
    ),
    entry("calendar-side-edit", "Edit { $title }", "calendar"),
    entry("calendar-side-skip", "Skip { $title } today", "calendar"),
    entry(
        "calendar-side-skip-hint",
        "Skips this occurrence of the session.",
        "calendar",
    ),
    entry("calendar-side-delete", "Delete { $title }", "calendar"),
    entry(
        "calendar-side-delete-hint",
        "Deletes this after you confirm.",
        "calendar",
    ),
    entry(
        "calendar-side-sessions-on",
        "Sessions on { $date }",
        "calendar",
    ),
    entry(
        "calendar-side-nothing-day",
        "Nothing planned for this day.",
        "calendar",
    ),
    entry("calendar-side-add", "Add to calendar", "calendar"),
    entry(
        "calendar-side-add-hint",
        "Adds this to the calendar.",
        "calendar",
    ),
    entry("calendar-side-exam-scheduler", "Exam Scheduler", "calendar"),
    entry(
        "calendar-side-planned-reviews",
        "Planned reviews",
        "calendar",
    ),
    entry("calendar-side-coming-up", "Coming up", "calendar"),
    entry(
        "calendar-side-nothing-upcoming",
        "Nothing in the next two weeks.",
        "calendar",
    ),
];
