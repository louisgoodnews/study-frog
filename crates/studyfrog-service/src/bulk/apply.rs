//! Applying one edit to many items, and the index refresh that follows the change.

use studyfrog_core::time::UnixMs;
use studyfrog_core::uid::Uid;
use studyfrog_store::overview::load_overview;
use studyfrog_store::poll::prime;
use studyfrog_store::reindex::reindex;

use crate::session::{ServiceError, VaultInfo, VaultSession, vault_info};

use super::item::one;
use super::trash_items::trash_items;
use super::types::{BulkDone, BulkEdit, Snapshot};

/// Reindex the vault after a change and describe it again.
pub(super) fn refresh(session: &mut VaultSession) -> Result<VaultInfo, ServiceError> {
    reindex(&mut session.conn, &session.root).map_err(ServiceError::Store)?;
    session.poll = prime(&session.root).map_err(ServiceError::Store)?;
    vault_info(&session.root, &session.conn)
}

/// Apply `edit` to the items; the ones that cannot be changed are listed, the rest are done.
pub fn bulk_apply(
    session: &mut VaultSession,
    uids: &[Uid],
    edit: &BulkEdit,
    now: UnixMs,
) -> Result<BulkDone, ServiceError> {
    if let BulkEdit::MoveTo(folder) | BulkEdit::AddTo(folder) = edit {
        let stacks = load_overview(&session.conn)
            .map_err(ServiceError::Store)?
            .stacks;
        if !stacks.iter().any(|s| s.folder == *folder) {
            return Err(ServiceError::Invalid(format!(
                "there is no stack \"{folder}\""
            )));
        }
    }
    if matches!(edit, BulkEdit::Delete) {
        return trash_items(session, uids);
    }
    let (mut undo, mut skipped, mut changed) = (Snapshot::default(), Vec::new(), 0);
    for uid in uids {
        match one(session, (*uid, edit, now), &mut undo) {
            Ok(()) => changed += 1,
            Err(e) => skipped.push(e.to_string()),
        }
    }
    let info = refresh(session)?;
    Ok(BulkDone {
        changed,
        skipped,
        undo,
        info,
    })
}
