//! Part 09 of the `ui-modals` entries of the key registry (EPIC-087).

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-modals` area (part 09).
pub(super) const ENTRIES: &[KeyEntry] = &[
    entry(
        "ui-modals-preview-stacks-pill",
        "{ $count } new stack(s)",
        "ui-modals",
    ),
    entry(
        "ui-modals-preview-with-schedule",
        "Import the review history",
        "ui-modals",
    ),
    entry("ui-modals-profiles-active", "Active", "ui-modals"),
    entry(
        "ui-modals-profiles-add-heading",
        "Add new profile",
        "ui-modals",
    ),
    entry("ui-modals-profiles-create", "Create profile", "ui-modals"),
    entry(
        "ui-modals-profiles-create-hint",
        "Makes a new profile with its own settings.",
        "ui-modals",
    ),
    entry(
        "ui-modals-profiles-current",
        "Profile: { $name }",
        "ui-modals",
    ),
    entry("ui-modals-profiles-delete", "Delete { $name }", "ui-modals"),
    entry(
        "ui-modals-profiles-delete-hint",
        "Deletes this after you confirm.",
        "ui-modals",
    ),
    entry(
        "ui-modals-profiles-delete-note",
        "This removes the profile's settings and API keys, not its vault folder.",
        "ui-modals",
    ),
    entry("ui-modals-profiles-keep", "Keep", "ui-modals"),
    entry(
        "ui-modals-profiles-keep-hint",
        "Keeps this as it is.",
        "ui-modals",
    ),
    entry("ui-modals-profiles-new-hint", "Profile name…", "ui-modals"),
    entry("ui-modals-profiles-new-label", "New profile", "ui-modals"),
    entry(
        "ui-modals-profiles-really-delete",
        "Really delete { $name }",
        "ui-modals",
    ),
    entry(
        "ui-modals-profiles-really-delete-hint",
        "Deletes this profile for good.",
        "ui-modals",
    ),
    entry(
        "ui-modals-profiles-switch-heading",
        "Switch profile",
        "ui-modals",
    ),
    entry(
        "ui-modals-profiles-switch-hint",
        "Switches to this profile.",
        "ui-modals",
    ),
    entry(
        "ui-modals-profiles-switch-to",
        "Switch to { $name }",
        "ui-modals",
    ),
    entry(
        "ui-modals-profiles-workspace",
        "Current active workspace",
        "ui-modals",
    ),
    entry("ui-modals-prompt", "Prompt", "ui-modals"),
    entry(
        "ui-modals-reference-answer",
        "Reference answer",
        "ui-modals",
    ),
    entry("ui-modals-size-add-pdf", "Add PDF ...", "ui-modals"),
    entry(
        "ui-modals-size-add-pdf-hint",
        "Adds a PDF file to this stack.",
        "ui-modals",
    ),
    entry("ui-modals-size-enlarge", "Enlarge the dialog", "ui-modals"),
    entry("ui-modals-size-import", "Import…", "ui-modals"),
    entry(
        "ui-modals-size-import-hint",
        "Opens the import dialog: pick a file or folder and see what it holds before importing.",
        "ui-modals",
    ),
    entry("ui-modals-size-more", "More", "ui-modals"),
    entry(
        "ui-modals-size-more-hint",
        "Shows more options.",
        "ui-modals",
    ),
    entry(
        "ui-modals-size-resize-a11y",
        "Resize the dialog",
        "ui-modals",
    ),
];
