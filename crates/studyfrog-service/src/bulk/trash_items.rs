//! Moving the selected items into the vault trash for a bulk delete (STORY-0327, DEC-0088). Nothing is
//! kept for undo: a trashed item is put back from the trash view.

use studyfrog_core::uid::Uid;
use studyfrog_md::doc::Doc;

use crate::document::load_document;
use crate::session::{ServiceError, VaultSession};
use crate::trash_move::trash_unindexed;

use super::apply::refresh;
use super::types::{BulkDone, Snapshot};

/// Moves each item into the trash, then re-reads the index once. The items that cannot be moved are
/// listed with the reason, and the rest are done.
pub(super) fn trash_items(
    session: &mut VaultSession,
    uids: &[Uid],
) -> Result<BulkDone, ServiceError> {
    let (mut skipped, mut changed) = (Vec::new(), 0);
    for uid in uids {
        match load_document(session, *uid) {
            Ok(loaded) if matches!(loaded.doc, Doc::Stack(_)) => {
                skipped.push("a stack is not changed here".to_owned());
            }
            Ok(loaded) => match trash_unindexed(session, &loaded.path) {
                Ok(_) => changed += 1,
                Err(e) => skipped.push(e.to_string()),
            },
            Err(e) => skipped.push(e.to_string()),
        }
    }
    let info = refresh(session)?;
    Ok(BulkDone {
        changed,
        skipped,
        undo: Snapshot::default(),
        info,
    })
}
