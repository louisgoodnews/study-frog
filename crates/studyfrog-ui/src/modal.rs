//! The modal dialogs (create an item, open a vault) and the toasts that can open them. Pure.
//! The state changes are in `modal_apply.rs` and `modal_submit.rs`; the messages that call other modules by value are
//! routed here.
use crate::effect::Effect;
use crate::state::{Screen, State};

pub use crate::modal_types::{
    CreateForm, CreateOutcome, Field, Modal, ModalMsg, Toast, ToastAction, problem, stack_labels,
};

fn click_toast(state: State, i: usize) -> (State, Vec<Effect>) {
    let mut state = state;
    let fx = click_toast_in_place(&mut state, i);
    (state, fx)
}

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
