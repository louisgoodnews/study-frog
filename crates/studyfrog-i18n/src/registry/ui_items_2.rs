//! The `ui-items` entries of the key registry, part 2 (EPIC-087). Generated from `locales/en`.

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-items` area, part 2.
pub(super) const PART_2: &[KeyEntry] = &[
    entry(
        "ui-items-comments-input-hint",
        "Write a comment…",
        "ui-items",
    ),
    entry("ui-items-details-heading", "Details", "ui-items"),
    entry("ui-items-details-tab-comments", "Comments", "ui-items"),
    entry("ui-items-details-tab-learning", "Learning", "ui-items"),
    entry("ui-items-details-tab-properties", "Properties", "ui-items"),
    entry("ui-items-details-tab-relations", "Relations", "ui-items"),
    entry("ui-items-details-tab-schedule", "Schedule", "ui-items"),
    entry("ui-items-due-change", "Change due date", "ui-items"),
    entry("ui-items-due-date", "Due { $date }", "ui-items"),
    entry("ui-items-due-edit-stack", "Edit stack", "ui-items"),
    entry(
        "ui-items-due-edit-stack-hint",
        "Opens the stack's settings to change them.",
        "ui-items",
    ),
    entry(
        "ui-items-due-hint",
        "Shows or sets the deadline of this stack.",
        "ui-items",
    ),
    entry("ui-items-due-none", "No due date", "ui-items"),
    entry("ui-items-due-set", "Set due date", "ui-items"),
    entry("ui-items-exam-pacer", "Exam pacer", "ui-items"),
    entry("ui-items-export", "Export…", "ui-items"),
    entry(
        "ui-items-export-hint",
        "Opens the export dialog: choose a format and where to write the file.",
        "ui-items",
    ),
    entry("ui-items-fam-average", "Familiarity (average)", "ui-items"),
    entry(
        "ui-items-fam-avg-difficulty",
        "Average difficulty { $difficulty }",
        "ui-items",
    ),
    entry("ui-items-fam-heading", "Familiarity", "ui-items"),
    entry("ui-items-fam-now", "{ $label } { $percent } %", "ui-items"),
    entry(
        "ui-items-fam-over-time",
        "Over time: { $summary }",
        "ui-items",
    ),
    entry("ui-items-fam-single", "Familiarity", "ui-items"),
    entry("ui-items-from-stack", "(from { $stack })", "ui-items"),
    entry("ui-items-goals-discard", "Discard changes", "ui-items"),
    entry(
        "ui-items-goals-discard-hint",
        "Throws away the unsaved changes.",
        "ui-items",
    ),
    entry("ui-items-goals-editor-label", "Goals", "ui-items"),
    entry("ui-items-goals-loading", "Reading the goals…", "ui-items"),
    entry(
        "ui-items-goals-prompt",
        "What do you want to reach with this stack? Write a bullet list; check boxes (- [ ]) are fine. It is saved under a Goals heading in the stack's file.",
        "ui-items",
    ),
    entry("ui-items-goals-save", "Save goals", "ui-items"),
];
