//! Executes a delete, keeping the bytes of every file so that the delete can be undone.

use std::fs;

use crate::folder_ops_rollback::rollback;
use crate::folder_ops_types::{DeletePlan, FolderSnapshot, UndoAction};
use crate::session::{ServiceError, VaultInfo, VaultSession};

use super::common::{io_err, refresh};

/// Execute deleting a folder or file.
pub fn execute_delete(
    session: &mut VaultSession,
    plan: &DeletePlan,
) -> Result<(VaultInfo, FolderSnapshot), ServiceError> {
    execute_delete_with_fault(session, plan, None)
}

/// Execute delete with optional fault injection for rollback testing.
pub fn execute_delete_with_fault(
    session: &mut VaultSession,
    plan: &DeletePlan,
    fault_step: Option<usize>,
) -> Result<(VaultInfo, FolderSnapshot), ServiceError> {
    let mut actions = Vec::new();
    let mut step = 0;

    let res: Result<(), ServiceError> = (|| {
        for rel in &plan.files_to_delete {
            let full = session.root.join(rel);
            let bytes = fs::read(&full).map_err(|e| io_err(rel, &e))?;
            actions.push(UndoAction::RecreateFile(rel.clone(), bytes));
        }
        step += 1;
        if fault_step == Some(step) {
            return Err(ServiceError::Invalid(
                "simulated fault before delete".into(),
            ));
        }
        let target_full = session.root.join(&plan.target);
        if plan.is_folder {
            fs::remove_dir_all(&target_full).map_err(|e| io_err(&plan.target, &e))?;
        } else {
            fs::remove_file(&target_full).map_err(|e| io_err(&plan.target, &e))?;
        }
        Ok(())
    })();

    if let Err(e) = res {
        rollback(&session.root, &session.conn, &actions);
        return Err(e);
    }
    let info = refresh(session)?;
    Ok((info, FolderSnapshot(actions)))
}
