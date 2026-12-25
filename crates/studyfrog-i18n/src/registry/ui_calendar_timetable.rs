//! The `ui-calendar` timetable and date-picker entries of the key registry (EPIC-087).

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-calendar` timetable and date-picker areas.
pub const ENTRIES: &[KeyEntry] = &[
    entry("calendar-timetable-class", "Class", "calendar"),
    entry(
        "calendar-timetable-time-span",
        "{ $span } ({ $duration } min)",
        "calendar",
    ),
    entry("calendar-timetable-room", "Room: { $room }", "calendar"),
    entry(
        "calendar-timetable-instructor",
        "Instructor: { $instructor }",
        "calendar",
    ),
    entry(
        "calendar-timetable-delete-hint",
        "Deletes this timetable entry after you confirm.",
        "calendar",
    ),
    entry("calendar-timetable-panel-title", "Timetable", "calendar"),
    entry(
        "calendar-timetable-empty",
        "No lectures or lessons yet. Add them in the Calendar's Timetable view.",
        "calendar",
    ),
    entry(
        "calendar-timetable-edit-heading",
        "Edit Timetable Entry",
        "calendar",
    ),
    entry(
        "calendar-timetable-new-heading",
        "New Lecture / Class",
        "calendar",
    ),
    entry(
        "calendar-timetable-course-title",
        "Course Title:",
        "calendar",
    ),
    entry("calendar-timetable-day", "Day:", "calendar"),
    entry("calendar-timetable-start-time", "Start time:", "calendar"),
    entry("calendar-timetable-duration", "Duration (min):", "calendar"),
    entry(
        "calendar-timetable-location",
        "Room / Location:",
        "calendar",
    ),
    entry(
        "calendar-timetable-instructor-label",
        "Instructor:",
        "calendar",
    ),
    entry(
        "calendar-timetable-linked-stack",
        "Linked Stack:",
        "calendar",
    ),
    entry("calendar-timetable-none", "None", "calendar"),
    entry("calendar-timetable-save", "Save", "calendar"),
    entry(
        "calendar-timetable-save-hint",
        "Saves this timetable entry.",
        "calendar",
    ),
    entry("calendar-timetable-cancel", "Cancel", "calendar"),
    entry(
        "calendar-timetable-cancel-hint",
        "Closes this without making the change.",
        "calendar",
    ),
    entry(
        "calendar-timetable-heading",
        "Weekly Academic Timetable",
        "calendar",
    ),
    entry(
        "calendar-timetable-add",
        "+ Add lecture / class",
        "calendar",
    ),
    entry(
        "calendar-timetable-add-hint",
        "Adds a lecture or class to the timetable.",
        "calendar",
    ),
    entry(
        "calendar-timetable-day-empty",
        "No scheduled lectures or lessons",
        "calendar",
    ),
    entry(
        "calendar-datepicker-close",
        "Close the date picker",
        "calendar",
    ),
    entry("calendar-datepicker-pick", "Pick date", "calendar"),
    entry(
        "calendar-datepicker-pick-hint",
        "Opens the calendar to pick a day.",
        "calendar",
    ),
    entry("calendar-datepicker-earlier", "Earlier month", "calendar"),
    entry(
        "calendar-datepicker-earlier-hint",
        "Goes to an earlier month.",
        "calendar",
    ),
    entry("calendar-datepicker-later", "Later month", "calendar"),
    entry(
        "calendar-datepicker-later-hint",
        "Goes to a later month.",
        "calendar",
    ),
    entry(
        "calendar-datepicker-pick-day-hint",
        "Picks this day.",
        "calendar",
    ),
];
