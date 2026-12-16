//! Executes a rename, with the link rewrites it needs, and rolls back when a step fails.

use std::fs;

use crate::create::write_new;
use crate::folder_ops_rollback::rollback;
use crate::folder_ops_types::{FolderSnapshot, RenamePlan, UndoAction};
use crate::session::{ServiceError, VaultInfo, VaultSession};

use super::common::{io_err, refresh};

/// Execute renaming a folder or file.
pub fn execute_rename(
    session: &mut VaultSession,
    plan: &RenamePlan,
) -> Result<(VaultInfo, FolderSnapshot), ServiceError> {
    execute_rename_with_fault(session, plan, None)
}

/// Execute rename with optional fault injection for rollback testing.
pub fn execute_rename_with_fault(
    session: &mut VaultSession,
    plan: &RenamePlan,
    fault_step: Option<usize>,
) -> Result<(VaultInfo, FolderSnapshot), ServiceError> {
    let mut actions = Vec::new();
    let mut step = 0;

    let res: Result<(), ServiceError> = (|| {
        let (src_full, dst_full) = (session.root.join(&plan.src), session.root.join(&plan.dst));
        if let Some(parent) = dst_full.parent() {
            fs::create_dir_all(parent).map_err(|e| io_err(&plan.dst, &e))?;
        }
        step += 1;
        if fault_step == Some(step) {
            return Err(ServiceError::Invalid(
                "simulated fault before rename".into(),
            ));
        }
        fs::rename(&src_full, &dst_full).map_err(|e| io_err(&plan.src, &e))?;
        actions.push(UndoAction::MovePath {
            from: plan.dst.clone(),
            to: plan.src.clone(),
        });
        for rw in &plan.link_rewrites {
            step += 1;
            if fault_step == Some(step) {
                return Err(ServiceError::Invalid(
                    "simulated fault during link rewrite".into(),
                ));
            }
            actions.push(UndoAction::WriteFile(
                rw.path.clone(),
                rw.old_content.clone(),
            ));
            write_new(&session.root.join(&rw.path), &rw.new_content)?;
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
