//! The modal dialogs (create an item, open a vault) and the toasts that can open them. Pure.
//! The state changes are in `modal_apply.rs` and `modal_submit.rs`; the messages that call other modules by value are
//! routed here.
use crate::effect::Effect;
use crate::state::{Screen, State};

pub use crate::modal_types::{
    CreateForm, CreateOutcome, Field, Modal, ModalMsg, Toast, ToastAction, problem, stack_labels,
};

/// The toast at `i` is removed and its action runs in place.
fn click_toast_in_place(state: &mut State, i: usize) -> Vec<Effect> {
    let Some(toast) = state.toasts.get(i).cloned() else {
        return Vec::new();
    };
    state.toasts.remove(i);
    match toast.action {
        ToastAction::OpenVaultDialog => {
            state.modal = Some(Modal::Vault);
            Vec::new()
        }
        ToastAction::Dismiss => Vec::new(),
        ToastAction::OpenCalendar => crate::nav::navigate_in_place(state, Screen::Calendar),
        ToastAction::UndoMark(snap) => vec![Effect::StackMark(
            crate::stack_mark_ui::StackMarkEffect::Undo(snap),
        )],
        ToastAction::OpenPdf(path) => crate::pdf_ui::open_in_place(state, path, 0),
        ToastAction::OpenFolder(_) => crate::nav::navigate_in_place(state, Screen::Folders),
    }
}

/// Handle the modal and toast messages. Every change is applied in place by [`apply`].
pub fn update(state: State, msg: ModalMsg) -> (State, Vec<Effect>) {
    let mut state = state;
    let fx = apply(&mut state, msg);
    (state, fx)
}

/// Applies a modal or toast message to the state and returns its effects.
fn apply(state: &mut State, msg: ModalMsg) -> Vec<Effect> {
    match msg {
        ModalMsg::TourStart => {
            let mut fx = crate::tutorial::answered_in_place(state);
            fx.extend(crate::tutorial::apply(
                state,
                crate::tutorial::TutorialMsg::Start,
            ));
            fx
        }
        ModalMsg::TourDecline => crate::tutorial::answered_in_place(state),
        ModalMsg::ToastClicked(i) => click_toast_in_place(state, i),
        m => crate::modal_apply::apply(state, m),
    }
}
