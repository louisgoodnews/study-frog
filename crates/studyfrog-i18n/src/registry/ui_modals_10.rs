//! Part 10 of the `ui-modals` entries of the key registry (EPIC-087).

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-modals` area (part 10).
pub(super) const ENTRIES: &[KeyEntry] = &[
    entry("ui-modals-size-shrink", "Shrink the dialog", "ui-modals"),
    entry(
        "ui-modals-size-toggle-hint",
        "Makes the dialog wider, or back to its normal width.",
        "ui-modals",
    ),
    entry("ui-modals-subjects-add-subject", "Add subject", "ui-modals"),
    entry(
        "ui-modals-subjects-add-subject-hint",
        "Adds a subject to the stack.",
        "ui-modals",
    ),
    entry("ui-modals-subjects-add-teacher", "Add teacher", "ui-modals"),
    entry(
        "ui-modals-subjects-add-teacher-hint",
        "Adds a teacher to the timetable entry.",
        "ui-modals",
    ),
    entry(
        "ui-modals-subjects-heading",
        "Subjects and teachers",
        "ui-modals",
    ),
    entry(
        "ui-modals-subjects-intro",
        "A subject has one teacher. A stack can have several subjects, and what is inside a stack takes its subjects.",
        "ui-modals",
    ),
    entry("ui-modals-subjects-name-hint", "name", "ui-modals"),
    entry("ui-modals-subjects-new-subject", "New subject", "ui-modals"),
    entry("ui-modals-subjects-new-teacher", "New teacher", "ui-modals"),
    entry("ui-modals-subjects-no-teacher", "No teacher", "ui-modals"),
    entry(
        "ui-modals-subjects-remove-subject",
        "Remove subject { $subject }",
        "ui-modals",
    ),
    entry(
        "ui-modals-subjects-remove-subject-hint",
        "Removes this subject from the stack.",
        "ui-modals",
    ),
    entry(
        "ui-modals-subjects-remove-teacher",
        "Remove teacher { $teacher }",
        "ui-modals",
    ),
    entry(
        "ui-modals-subjects-remove-teacher-hint",
        "Removes this teacher from the timetable entry.",
        "ui-modals",
    ),
    entry("ui-modals-subjects-subjects", "Subjects", "ui-modals"),
    entry("ui-modals-subjects-taught-by", "Taught by", "ui-modals"),
    entry(
        "ui-modals-subjects-teacher-of-a11y",
        "Teacher of { $subject }",
        "ui-modals",
    ),
    entry("ui-modals-subjects-teachers", "Teachers", "ui-modals"),
    entry("ui-modals-subjects-the-new", "the new subject", "ui-modals"),
    entry("ui-modals-tags", "Tags", "ui-modals"),
    entry("ui-modals-tags-hint", "comma separated", "ui-modals"),
    entry("ui-modals-title", "Title", "ui-modals"),
    entry(
        "ui-modals-toast-dismiss-a11y",
        "Dismiss notification",
        "ui-modals",
    ),
    entry(
        "ui-modals-toast-open-hint",
        "Opens the notification it describes.",
        "ui-modals",
    ),
    entry(
        "ui-modals-transfer-export-hint",
        "Writes the library or a stack to a file.",
        "ui-modals",
    ),
    entry(
        "ui-modals-transfer-import-hint",
        "Reads cards, notes or stacks from a file or folder.",
        "ui-modals",
    ),
    entry("ui-modals-transfer-import-tab", "Import", "ui-modals"),
    entry("ui-modals-transfer-title", "Import and export", "ui-modals"),
];
