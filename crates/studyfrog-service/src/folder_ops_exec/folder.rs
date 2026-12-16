//! Executes a folder creation and records how to undo it.

use std::fs;

use crate::folder_ops_types::{CreateFolderPlan, FolderSnapshot, UndoAction};
use crate::session::{ServiceError, VaultInfo, VaultSession};

use super::common::{io_err, refresh};

/// Execute folder creation.
pub fn execute_create_folder(
    session: &mut VaultSession,
    plan: &CreateFolderPlan,
) -> Result<(VaultInfo, FolderSnapshot), ServiceError> {
    let full = session.root.join(&plan.path);
    fs::create_dir_all(&full).map_err(|e| io_err(&plan.path, &e))?;
    let snap = FolderSnapshot(vec![UndoAction::DeleteDir(plan.path.clone())]);
    let info = refresh(session)?;
    Ok((info, snap))
}
