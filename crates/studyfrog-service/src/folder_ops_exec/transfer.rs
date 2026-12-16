//! Executes a move, with its document updates, link rewrites and memory drops, and rolls back when a step fails.

use std::fs;

use rusqlite::params;
use studyfrog_md::ulid::format_ulid;

use crate::create::write_new;
use crate::folder_ops_rollback::rollback;
use crate::folder_ops_types::{FolderSnapshot, MovePlan, UndoAction};
use crate::session::{ServiceError, VaultInfo, VaultSession};

use super::common::{io_err, refresh};

/// Execute moving a folder or file.
pub fn execute_move(
    session: &mut VaultSession,
    plan: &MovePlan,
) -> Result<(VaultInfo, FolderSnapshot), ServiceError> {
    execute_move_with_fault(session, plan, None)
}

/// Execute move with optional fault injection for rollback testing.
pub fn execute_move_with_fault(
    session: &mut VaultSession,
    plan: &MovePlan,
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
            return Err(ServiceError::Invalid("simulated fault before move".into()));
        }
        fs::rename(&src_full, &dst_full).map_err(|e| io_err(&plan.src, &e))?;
        actions.push(UndoAction::MovePath {
            from: plan.dst.clone(),
            to: plan.src.clone(),
        });
        for update in &plan.doc_updates {
            step += 1;
            if fault_step == Some(step) {
                return Err(ServiceError::Invalid(
                    "simulated fault during doc update".into(),
                ));
            }
            actions.push(UndoAction::WriteFile(
                update.path.clone(),
                update.old_content.clone(),
            ));
            write_new(&session.root.join(&update.path), &update.new_content)?;
        }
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
        for (item_uid, stack_uid, mem, sm2) in &plan.dropped_memory {
            step += 1;
            if fault_step == Some(step) {
                return Err(ServiceError::Invalid(
                    "simulated fault during memory drop".into(),
                ));
            }
            actions.push(UndoAction::RestoreMemory {
                item_uid: *item_uid,
                stack_uid: *stack_uid,
                mem: *mem,
                sm2: *sm2,
            });
            let item_str = format_ulid(*item_uid);
            let stack_str = format_ulid(*stack_uid);
            let _ = session.conn.execute(
                "DELETE FROM mem_state WHERE item_uid = ?1 AND stack_uid = ?2",
                params![item_str, stack_str],
            );
            let _ = session.conn.execute(
                "DELETE FROM sm2_state WHERE item_uid = ?1 AND stack_uid = ?2",
                params![item_str, stack_str],
            );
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
