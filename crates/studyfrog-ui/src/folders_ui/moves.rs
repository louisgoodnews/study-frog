//! Folders messages that move or delete an item, with their plan and confirmation steps.

use crate::effect::Effect;
use crate::folders_types::{FolderEffect, FoldersMsg};
use crate::state::{Notice, NoticeKind, State};

/// Applies one move or delete message to the state in place and returns its effects.
pub(super) fn apply(state: &mut State, msg: FoldersMsg) -> Vec<Effect> {
    match msg {
        FoldersMsg::AskMove(src) => {
            state.folders.move_target = Some((src, String::new()));
            Vec::new()
        }
        FoldersMsg::SetMoveTarget(target) => {
            if let Some((_, t)) = &mut state.folders.move_target {
                *t = target;
            }
            Vec::new()
        }
        FoldersMsg::CommitMove => {
            if let Some((src, dst)) = state.folders.move_target.take() {
                return vec![Effect::Folders(FolderEffect::PlanMove {
                    src,
                    dst_folder: dst,
                })];
            }
            Vec::new()
        }
        FoldersMsg::MovePlanReady(Ok(plan)) => {
            if plan.is_cross_stack {
                state.folders.confirm_move = Some(Box::new(plan));
                Vec::new()
            } else {
                vec![Effect::Folders(FolderEffect::ExecuteMove(Box::new(plan)))]
            }
        }
        FoldersMsg::MovePlanReady(Err(e)) => {
            state.notice = Some(Notice {
                kind: NoticeKind::Error,
                text: e,
            });
            Vec::new()
        }
        FoldersMsg::ConfirmMove => {
            if let Some(plan) = state.folders.confirm_move.take() {
                return vec![Effect::Folders(FolderEffect::ExecuteMove(plan))];
            }
            Vec::new()
        }
        FoldersMsg::CancelMove => {
            state.folders.confirm_move = None;
            Vec::new()
        }
        FoldersMsg::AskDelete(path) => vec![Effect::Folders(FolderEffect::PlanDelete(path))],
        FoldersMsg::DeletePlanReady(Ok(plan)) => {
            state.folders.confirm_delete = Some(Box::new(plan));
            Vec::new()
        }
        FoldersMsg::DeletePlanReady(Err(e)) => {
            state.notice = Some(Notice {
                kind: NoticeKind::Error,
                text: e,
            });
            Vec::new()
        }
        FoldersMsg::ConfirmDelete => {
            if let Some(plan) = state.folders.confirm_delete.take() {
                return vec![Effect::Folders(FolderEffect::ExecuteDelete(plan))];
            }
            Vec::new()
        }
        FoldersMsg::CancelDelete => {
            state.folders.confirm_delete = None;
            Vec::new()
        }
        _ => unreachable!("the router sends only this group's messages here"),
    }
}
