//! Executing folder effects against the vault filesystem.

use std::fs;

use studyfrog_service::create::{fresh_id_source, slug};
use studyfrog_service::folder_ops::{execute_delete, execute_move, plan_delete, plan_move};
use studyfrog_service::session::vault_info;
use studyfrog_service::stack_mark::mark_as_stack;

use crate::exec::Worker;
use crate::folders_types::{FolderEffect, FoldersMsg};
use crate::msg::Msg;

mod create;
mod scan;

use create::create_note;
use scan::scan_vault;

/// Execute a folder effect.
pub fn execute(w: &mut Worker, effect: FolderEffect, now_ns: i64) -> Vec<Msg> {
    let Some(session) = &mut w.session else {
        return vec![Msg::Folders(FoldersMsg::OpDone(Err(
            crate::view::help::tr("ui-exec-no-vault"),
        )))];
    };

    match effect {
        FolderEffect::Scan => {
            let entries = scan_vault(&session.root);
            vec![Msg::Folders(FoldersMsg::Scanned(entries))]
        }
        FolderEffect::CreateNote { folder, title } => {
            let res = create_note(session, &folder, &title, now_ns);
            vec![Msg::Folders(FoldersMsg::OpDone(res))]
        }
        FolderEffect::CreateFolder {
            parent,
            name,
            is_stack,
        } => {
            let rel = if parent.is_empty() {
                slug(&name)
            } else {
                format!("{parent}/{}", slug(&name))
            };
            let dir = session.root.join(&rel);
            let res = fs::create_dir_all(&dir)
                .map_err(|e| e.to_string())
                .and_then(|()| {
                    if is_stack {
                        let now_ms = (now_ns / 1_000_000) as u64;
                        let ids = fresh_id_source(now_ms).map_err(|e| e.to_string())?;
                        mark_as_stack(session, &rel, ids)
                            .map(|(info, _, _)| info)
                            .map_err(|e| e.to_string())
                    } else {
                        vault_info(&session.root, &session.conn).map_err(|e| e.to_string())
                    }
                });
            vec![Msg::Folders(FoldersMsg::OpDone(res))]
        }
        FolderEffect::Rename { src, new_name } => {
            let res = studyfrog_service::folder_ops::rename_path(session, &src, &new_name)
                .map(|(info, _, _)| info)
                .map_err(|e| e.to_string());
            vec![Msg::Folders(FoldersMsg::OpDone(res))]
        }
        FolderEffect::PlanMove { src, dst_folder } => {
            let res = plan_move(session, &src, &dst_folder).map_err(|e| e.to_string());
            vec![Msg::Folders(FoldersMsg::MovePlanReady(res))]
        }
        FolderEffect::ExecuteMove(plan) => {
            let res = execute_move(session, &plan)
                .map(|(info, _)| info)
                .map_err(|e| e.to_string());
            vec![Msg::Folders(FoldersMsg::OpDone(res))]
        }
        FolderEffect::PlanDelete(target) => {
            let res = plan_delete(session, &target).map_err(|e| e.to_string());
            vec![Msg::Folders(FoldersMsg::DeletePlanReady(res))]
        }
        FolderEffect::ExecuteDelete(plan) => {
            let res = execute_delete(session, &plan)
                .map(|(info, _)| info)
                .map_err(|e| e.to_string());
            vec![Msg::Folders(FoldersMsg::OpDone(res))]
        }
        FolderEffect::MarkStack(folder) => {
            let now_ms = (now_ns / 1_000_000) as u64;
            let res = fresh_id_source(now_ms)
                .map_err(|e| e.to_string())
                .and_then(|ids| mark_as_stack(session, &folder, ids).map_err(|e| e.to_string()))
                .map(|(info, _, _)| info);
            vec![Msg::Folders(FoldersMsg::OpDone(res))]
        }
    }
}
