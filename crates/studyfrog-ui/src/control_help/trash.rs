//! The command table rows of the trash (STORY-0327): the list, restore, delete for good and empty.

use crate::control_help::Row;

/// Rows for `trash ...`.
pub const ROWS: &[Row] = &[
    (
        "trash list",
        "the trashed deletions as the trash section last read them (JSON, with the days left); null until it is read",
        "read",
    ),
    (
        "trash restore <ID>",
        "TrashMsg::Restore(id) -> Effect::Trash(Restore); the id is the one trash list gives",
        "write",
    ),
    (
        "trash delete <ID>",
        "TrashMsg::DeleteForever(id) -> Effect::Trash(DeleteForever); deletes the entry for good",
        "destructive",
    ),
    (
        "trash empty",
        "TrashMsg::Empty -> Effect::Trash(Empty); deletes every entry in the trash for good",
        "destructive",
    ),
];
