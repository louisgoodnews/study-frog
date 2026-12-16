//! Reverts a recorded folder operation.

use crate::folder_ops_rollback::rollback;
use crate::folder_ops_types::FolderSnapshot;
use crate::session::{ServiceError, VaultInfo, VaultSession};

use super::common::refresh;

/// Revert all operations recorded in a `FolderSnapshot`.
pub fn undo_folder_op(
    session: &mut VaultSession,
    snapshot: &FolderSnapshot,
) -> Result<VaultInfo, ServiceError> {
    rollback(&session.root, &session.conn, &snapshot.0);
    refresh(session)
}
