//! Wave 2 key registry entries, part 8: modals, toasts, and tutorial steps.

use super::KeyEntry;
use crate::registry::entry;

/// Wave 2 registry entries, part 8.
pub const ENTRIES: &[KeyEntry] = &[
    entry("ui-modals-error-title", "Error", "ui-modals"),
    entry(
        "ui-modals-create-bad-due-date",
        "The due date must look like 2026-12-31.",
        "ui-modals",
    ),
    entry(
        "ui-modals-create-need-title",
        "Give it a title.",
        "ui-modals",
    ),
    entry(
        "ui-modals-create-need-question",
        "A question needs a prompt and a reference answer.",
        "ui-modals",
    ),
    entry(
        "ui-modals-create-need-stack",
        "Choose the stack it goes into.",
        "ui-modals",
    ),
    entry(
        "ui-modals-create-warn",
        "Created \"{ $title }\", but { $warning }",
        "ui-modals",
    ),
    entry(
        "ui-modals-create-ok",
        "Created \"{ $title }\".",
        "ui-modals",
    ),
    entry("ui-modals-toast-click-undo", "Click to undo", "ui-modals"),
    entry(
        "ui-modals-mark-unmarked-toast",
        "Made \"{ $title }\" a normal folder",
        "ui-modals",
    ),
    entry(
        "ui-modals-mark-marked-toast",
        "Made \"{ $title }\" a stack",
        "ui-modals",
    ),
    entry(
        "ui-modals-mark-undone-toast",
        "Reverted folder change",
        "ui-modals",
    ),
    entry(
        "ui-modals-mark-folder-created-toast",
        "Created folder \"{ $name }\"",
        "ui-modals",
    ),
    entry(
        "ui-modals-profile-change-failed",
        "The profile change failed: { $error }",
        "ui-modals",
    ),
    entry(
        "ui-modals-edit-load-failed",
        "Could not load card for editing: { $error }",
        "ui-modals",
    ),
    entry("ui-modals-edit-updated", "Item updated", "ui-modals"),
    entry(
        "ui-modals-edit-empty-title",
        "title cannot be empty",
        "ui-modals",
    ),
    entry(
        "ui-modals-subjects-need-teacher",
        "Type the teacher's name first.",
        "ui-modals",
    ),
    entry(
        "ui-modals-subjects-need-subject",
        "Type the subject's name first.",
        "ui-modals",
    ),
    entry(
        "ui-modals-transfer-need-stack-name",
        "Name the new stack first.",
        "ui-modals",
    ),
    entry(
        "ui-modals-transfer-imported",
        "Imported: { $created } created, { $replaced } replaced, { $skipped } left out.",
        "ui-modals",
    ),
    entry("ui-misc-tutorial-step-1-title", "Create a stack", "ui-misc"),
    entry(
        "ui-misc-tutorial-step-1-text",
        "A stack holds what you learn for one subject. Press \"+ Create\" in the top bar, choose Stack as the type, give it a name and create it.",
        "ui-misc",
    ),
    entry("ui-misc-tutorial-step-2-title", "Create a card", "ui-misc"),
    entry(
        "ui-misc-tutorial-step-2-text",
        "Press \"+ Create\" again, keep Card as the type, choose your stack as the parent, and write a question on the front and the answer on the back.",
        "ui-misc",
    ),
    entry("ui-misc-tutorial-step-3-title", "Rehearse it", "ui-misc"),
    entry(
        "ui-misc-tutorial-step-3-text",
        "Pick your stack, start the rehearsal, press Space to see the answer and rate how well you knew it with 1 to 4.",
        "ui-misc",
    ),
    entry("ui-misc-tutorial-step-4-title", "Plan a session", "ui-misc"),
    entry(
        "ui-misc-tutorial-step-4-text",
        "Choose a day in the calendar and add a study session for your stack, so StudyFrog reminds you.",
        "ui-misc",
    ),
];
