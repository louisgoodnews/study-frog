//! The `ui-folders` entries of the key registry, part 1 (EPIC-087). Generated from `locales/en`.

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-folders` area, part 1.
pub const PART_1: &[KeyEntry] = &[
    entry("folders-dialog-new-title", "New Folder", "ui-folders"),
    entry(
        "folders-dialog-create-in",
        "Create in: /{ $parent }",
        "ui-folders",
    ),
    entry(
        "folders-dialog-folder-name-a11y",
        "Folder name",
        "ui-folders",
    ),
    entry("folders-dialog-mark-stack", "Mark as stack", "ui-folders"),
    entry("folders-dialog-create", "Create", "ui-folders"),
    entry("folders-dialog-create-hint", "Creates it.", "ui-folders"),
    entry("folders-dialog-create-a11y", "Create folder", "ui-folders"),
    entry(
        "folders-dialog-cancel-hint",
        "Closes this without making the change.",
        "ui-folders",
    ),
    entry(
        "folders-dialog-cancel-new-a11y",
        "Cancel folder creation",
        "ui-folders",
    ),
    entry(
        "folders-dialog-confirm-move-title",
        "Confirm Move Across Stacks",
        "ui-folders",
    ),
    entry(
        "folders-dialog-confirm-move-body",
        "Moving { $count } items to '{ $title }'. This will change their primary stack.",
        "ui-folders",
    ),
    entry(
        "folders-dialog-confirm-move-btn",
        "Confirm Move",
        "ui-folders",
    ),
    entry(
        "folders-dialog-confirm-move-hint",
        "Moves the reviews as shown.",
        "ui-folders",
    ),
    entry(
        "folders-dialog-confirm-move-a11y",
        "Confirm move",
        "ui-folders",
    ),
    entry(
        "folders-dialog-cancel-move-a11y",
        "Cancel move",
        "ui-folders",
    ),
    entry(
        "folders-dialog-confirm-delete-title",
        "Confirm Deletion",
        "ui-folders",
    ),
    entry(
        "folders-dialog-confirm-delete-body",
        "Delete '{ $target }'? This will delete { $count } files.",
        "ui-folders",
    ),
    entry("folders-dialog-delete", "Delete", "ui-folders"),
    entry(
        "folders-dialog-delete-hint",
        "Deletes it for good, after you confirm.",
        "ui-folders",
    ),
    entry(
        "folders-dialog-confirm-delete-a11y",
        "Confirm delete",
        "ui-folders",
    ),
    entry(
        "folders-dialog-cancel-delete-a11y",
        "Cancel delete",
        "ui-folders",
    ),
    entry("folders-move-title", "Move \"{ $src }\"", "ui-folders"),
    entry(
        "folders-move-select-dest",
        "Select destination folder:",
        "ui-folders",
    ),
    entry("folders-move-root", "/ (root)", "ui-folders"),
    entry(
        "folders-move-root-a11y",
        "Destination root folder",
        "ui-folders",
    ),
    entry(
        "folders-move-folder-a11y",
        "Destination folder { $path }",
        "ui-folders",
    ),
    entry("folders-move-btn", "Move", "ui-folders"),
    entry(
        "folders-move-btn-hint",
        "Moves this to another place.",
        "ui-folders",
    ),
    entry("folders-move-entry-a11y", "Move entry", "ui-folders"),
    entry(
        "folders-move-cancel-a11y",
        "Cancel move destination",
        "ui-folders",
    ),
    entry("folders-headline-title", "Folders", "ui-folders"),
    entry("folders-count-folders", "{ $n ->", "ui-folders"),
    entry("folders-count-files", "{ $n ->", "ui-folders"),
    entry(
        "folders-headline-counts",
        "{ $folders }, { $files }",
        "ui-folders",
    ),
];
