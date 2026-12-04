//! The modal dialogs (create an item, open a vault) and the toasts that can open them. Pure.
//! The state changes are in `modal_apply.rs` and `modal_submit.rs`; the messages that call other modules by value are
//! routed here.
use crate::effect::Effect;
use crate::state::{Screen, State};

pub use crate::modal_types::{
    CreateForm, CreateOutcome, Field, Modal, ModalMsg, Toast, ToastAction, problem, stack_labels,
};

fn click_toast(state: State, i: usize) -> (State, Vec<Effect>) {
    let Some(toast) = state.toasts.get(i).cloned() else {
        return (state, Vec::new());
    };
    let mut state = state;
    state.toasts.remove(i);
    match toast.action {
        ToastAction::OpenVaultDialog => state.modal = Some(Modal::Vault),
        ToastAction::Dismiss => {}
        ToastAction::OpenCalendar => return crate::nav::navigate(state, Screen::Calendar),
        ToastAction::UndoMark(snap) => {
            return (
                state,
                vec![Effect::StackMark(
                    crate::stack_mark_ui::StackMarkEffect::Undo(snap),
                )],
            );
        }
        ToastAction::OpenPdf(path) => return crate::pdf_ui::open(state, path, 0),
        ToastAction::OpenFolder(_) => return crate::nav::navigate(state, Screen::Folders),
    }
    (state, Vec::new())
}

/// Handle the modal and toast messages. The tutorial and the toasts call their own modules by value; the rest are
/// applied in place.
pub fn update(state: State, msg: ModalMsg) -> (State, Vec<Effect>) {
    match msg {
        ModalMsg::TourStart => {
            let (state, mut fx) = crate::tutorial::answered(state);
            let (state, more) = crate::tutorial::update(state, crate::tutorial::TutorialMsg::Start);
            fx.extend(more);
            (state, fx)
        }
        ModalMsg::TourDecline => crate::tutorial::answered(state),
        ModalMsg::ToastClicked(i) => click_toast(state, i),
        m => {
            let mut state = state;
            let fx = crate::modal_apply::apply(&mut state, m);
            (state, fx)
        }
    }
}
