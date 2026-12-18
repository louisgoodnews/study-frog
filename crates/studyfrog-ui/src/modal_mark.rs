//! Handling modal messages for stack marking and unmarking (ADR 0011, TASK-0217). Works on the state in place.

use studyfrog_service::bulk::Snapshot;

use crate::effect::Effect;
use crate::modal_types::{Modal, ModalMsg, Toast, ToastAction};
use crate::stack_mark_ui::StackMarkEffect;
use crate::state::{Notice, NoticeKind, Selection, State};

/// Builds a toast that offers to undo a mark, staying until the user clicks it.
fn toast_undo(title: String, snap: Snapshot) -> Toast {
    Toast {
        title,
        detail: "Click to undo".to_owned(),
        action: ToastAction::UndoMark(snap),
        expires_ms: None,
    }
}

/// Builds an informational toast that carries no action and stays until dismissed.
fn toast_info(title: String) -> Toast {
    Toast {
        title,
        detail: String::new(),
        action: ToastAction::Dismiss,
        expires_ms: None,
    }
}

/// Shows `text` as an error notice and returns no effects.
fn error(state: &mut State, text: String) -> Vec<Effect> {
    state.notice = Some(Notice {
        kind: NoticeKind::Error,
        text,
    });
    Vec::new()
}

/// Applies one stack mark modal message to the state in place and returns its effects.
pub(crate) fn apply(state: &mut State, msg: ModalMsg) -> Vec<Effect> {
    match msg {
        ModalMsg::AskUnmark(folder) => vec![Effect::StackMark(StackMarkEffect::PlanUnmark(folder))],
        ModalMsg::UnmarkPlanLoaded(Ok(plan)) => {
            state.modal = Some(Modal::ConfirmUnmark(plan));
            Vec::new()
        }
        ModalMsg::UnmarkPlanLoaded(Err(e)) => error(state, e),
        ModalMsg::ConfirmUnmark(folder) => {
            state.modal = None;
            vec![Effect::StackMark(StackMarkEffect::Unmark(folder))]
        }
        ModalMsg::Unmarked(Ok((info, snap, plan))) => {
            state.modal = None;
            state.vault = Some(info);
            if let Selection::Stack(f) = &state.browser.selection
                && f == &plan.folder
            {
                state.browser.selection = plan
                    .target_folder
                    .clone()
                    .map_or(Selection::Nothing, Selection::Stack);
            }
            state.toasts.push(toast_undo(
                format!("Made \"{}\" a normal folder", plan.title),
                snap,
            ));
            Vec::new()
        }
        ModalMsg::Unmarked(Err(e)) => error(state, e),
        ModalMsg::MarkAsStack(folder) => vec![Effect::StackMark(StackMarkEffect::Mark(folder))],
        ModalMsg::Marked(Ok((info, snap, created))) => {
            state.vault = Some(info);
            state.toasts.push(toast_undo(
                format!("Made \"{}\" a stack", created.title),
                snap,
            ));
            Vec::new()
        }
        ModalMsg::Marked(Err(e)) => error(state, e),
        ModalMsg::UndoMark(snap) => vec![Effect::StackMark(StackMarkEffect::Undo(snap))],
        ModalMsg::MarkUndone(Ok(info)) => {
            state.vault = Some(info);
            state
                .toasts
                .push(toast_info("Reverted folder change".to_owned()));
            Vec::new()
        }
        ModalMsg::MarkUndone(Err(e)) => error(state, e),
        ModalMsg::CreatedFolder(Ok((info, name))) => {
            state.modal = None;
            state.vault = Some(info);
            state
                .toasts
                .push(toast_info(format!("Created folder \"{name}\"")));
            Vec::new()
        }
        ModalMsg::CreatedFolder(Err(e)) => error(state, e),
        ModalMsg::SetAnswerType(answer_type) => {
            if let Some(Modal::Create(f)) = &state.modal {
                let next = crate::modal_types::CreateForm {
                    answer_type,
                    error: None,
                    ..f.clone()
                };
                state.modal = Some(Modal::Create(next));
            }
            Vec::new()
        }
        ModalMsg::SetIsStack(is_stack) => {
            if let Some(Modal::Create(f)) = &state.modal {
                let next = crate::modal_types::CreateForm {
                    is_stack,
                    ..f.clone()
                };
                state.modal = Some(Modal::Create(next));
            }
            Vec::new()
        }
        _ => Vec::new(),
    }
}
