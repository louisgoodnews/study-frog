//! The `trash` entries of the key registry: the trash section of the settings screen (STORY-0327).

use super::{KeyEntry, entry};

/// Registry entries of the trash section, which lives in the `common` file.
pub const TRASH: &[KeyEntry] = &[
    entry("trash-title", "Trash", "trash"),
    entry(
        "trash-hint",
        "Deleted items wait here for 30 days, then they are deleted for good. Restore brings one back where it was.",
        "trash",
    ),
    entry("trash-empty-state", "The trash is empty.", "trash"),
    entry("trash-days-left", "{ $days } days left", "trash"),
    entry("trash-deleted-on", "Deleted on { $date }", "trash"),
    entry("trash-restore", "Restore", "trash"),
    entry(
        "trash-restore-hint",
        "Puts this item back where it was.",
        "trash",
    ),
    entry("trash-delete-now", "Delete for good", "trash"),
    entry(
        "trash-delete-now-hint",
        "Deletes this item for good now. This cannot be undone.",
        "trash",
    ),
    entry("trash-empty", "Empty trash…", "trash"),
    entry(
        "trash-empty-hint",
        "Deletes every item in the trash for good.",
        "trash",
    ),
    entry(
        "trash-empty-ask",
        "Delete everything in the trash for good? This cannot be undone.",
        "trash",
    ),
    entry("trash-empty-confirm", "Empty trash", "trash"),
    entry(
        "trash-failed",
        "The trash could not be changed: { $error }",
        "trash",
    ),
    entry("trash-restore-named", "Restore { $item }", "trash"),
    entry(
        "trash-delete-now-named",
        "Delete { $item } for good",
        "trash",
    ),
    entry(
        "trash-empty-cancel-hint",
        "Keeps the trash as it is.",
        "trash",
    ),
];
