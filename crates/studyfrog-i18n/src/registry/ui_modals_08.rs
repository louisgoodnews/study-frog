//! Part 08 of the `ui-modals` entries of the key registry (EPIC-087).

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-modals` area (part 08).
pub(super) const ENTRIES: &[KeyEntry] = &[
    entry("ui-modals-notify-all", "All", "ui-modals"),
    entry("ui-modals-notify-clear", "Clear all", "ui-modals"),
    entry(
        "ui-modals-notify-clear-hint",
        "Clears everything.",
        "ui-modals",
    ),
    entry("ui-modals-notify-empty-all", "Nothing yet.", "ui-modals"),
    entry("ui-modals-notify-empty-errors", "No errors.", "ui-modals"),
    entry(
        "ui-modals-notify-empty-unread",
        "Everything is read.",
        "ui-modals",
    ),
    entry("ui-modals-notify-errors", "Errors", "ui-modals"),
    entry(
        "ui-modals-notify-filter-a11y",
        "Show: { $filter }",
        "ui-modals",
    ),
    entry(
        "ui-modals-notify-heading",
        "Notifications ({ $unread } unread)",
        "ui-modals",
    ),
    entry("ui-modals-notify-mark-all", "Mark all read", "ui-modals"),
    entry(
        "ui-modals-notify-mark-all-hint",
        "Marks every notification as read.",
        "ui-modals",
    ),
    entry("ui-modals-notify-mark-read", "Mark read", "ui-modals"),
    entry("ui-modals-notify-mark-unread", "Mark unread", "ui-modals"),
    entry(
        "ui-modals-notify-open-hint",
        "Opens what this notice is about.",
        "ui-modals",
    ),
    entry("ui-modals-notify-unread", "Unread", "ui-modals"),
    entry("ui-modals-policy-keep-both", "Keep both", "ui-modals"),
    entry("ui-modals-policy-replace", "Replace", "ui-modals"),
    entry("ui-modals-policy-skip", "Skip", "ui-modals"),
    entry("ui-modals-preview", "Preview", "ui-modals"),
    entry(
        "ui-modals-preview-counts",
        "{ $create } to create, { $dup } already exist, { $err } with errors, { $stacks } new stack(s), { $files } picture or PDF file(s)",
        "ui-modals",
    ),
    entry(
        "ui-modals-preview-dup-label",
        "Items that exist:",
        "ui-modals",
    ),
    entry(
        "ui-modals-preview-dup-pill",
        "{ $count } duplicate(s)",
        "ui-modals",
    ),
    entry(
        "ui-modals-preview-err-pill",
        "{ $count } error(s)",
        "ui-modals",
    ),
    entry(
        "ui-modals-preview-flatten",
        "Put all items directly into '{ $target }'",
        "ui-modals",
    ),
    entry(
        "ui-modals-preview-flatten-hint",
        "Ignore sub-stack paths in the file so items land directly in the chosen stack",
        "ui-modals",
    ),
    entry(
        "ui-modals-preview-found",
        "{ $adapter } found { $total } item(s)",
        "ui-modals",
    ),
    entry(
        "ui-modals-preview-hint",
        "Shows what the import would do, without writing anything.",
        "ui-modals",
    ),
    entry(
        "ui-modals-preview-import-hint",
        "Imports the items shown, into the destination you chose.",
        "ui-modals",
    ),
    entry(
        "ui-modals-preview-in-folder",
        "in { $folder } ({ $verdict })",
        "ui-modals",
    ),
    entry("ui-modals-preview-new-pill", "{ $count } new", "ui-modals"),
];
