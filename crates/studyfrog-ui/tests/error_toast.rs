#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! An error on screen raises an error toast, so it is seen when the dialog or the status bar is out of view (TASK-0327).

mod common;

use common::views::open_model;
use studyfrog_ui::modal::{Field, Modal, ModalMsg, ToastAction};
use studyfrog_ui::model::{Model, apply};
use studyfrog_ui::msg::{Msg, MsgBrowse};

fn modal(m: &mut Model, msg: ModalMsg) {
    apply(m, Msg::Modal(msg));
}

#[test]
fn a_refused_create_raises_an_error_toast_with_its_message_and_a_dismiss_action() {
    let mut m = open_model();
    modal(&mut m, ModalMsg::OpenCreateStack);
    modal(&mut m, ModalMsg::Edit(Field::Title, "Verbs".into()));
    modal(&mut m, ModalMsg::Submit);
    let text = "no randomness available: no entropy source";
    modal(&mut m, ModalMsg::Created(Err(text.into())));

    assert_eq!(m.state.toasts.len(), 1, "one error, one toast");
    let toast = &m.state.toasts[0];
    assert_eq!(
        (toast.title.as_str(), toast.detail.as_str()),
        ("Error", text)
    );
    assert_eq!(toast.action, ToastAction::Dismiss);
    assert!(
        matches!(&m.state.modal, Some(Modal::Create(f)) if f.error.as_deref() == Some(text)),
        "the dialog keeps its own error too"
    );

    modal(&mut m, ModalMsg::ToastDismissed(0));
    assert!(m.state.toasts.is_empty(), "the dismiss action removes it");
}

#[test]
fn an_error_that_stays_on_screen_is_not_raised_again() {
    let mut m = open_model();
    modal(&mut m, ModalMsg::OpenCreateStack);
    modal(&mut m, ModalMsg::Edit(Field::Title, "Verbs".into()));
    modal(&mut m, ModalMsg::Submit);
    modal(&mut m, ModalMsg::Created(Err("disk full".into())));
    modal(&mut m, ModalMsg::Created(Err("disk full".into())));
    assert_eq!(m.state.toasts.len(), 1, "the same error still on screen");
}

#[test]
fn a_status_bar_error_raises_an_error_toast_with_the_same_text() {
    let mut m = Model::default();
    apply(
        &mut m,
        Msg::Browse(MsgBrowse::ItemsLoaded(Err("disk".into()))),
    );
    let text = m
        .state
        .notice
        .as_ref()
        .expect("the status bar shows it")
        .text
        .clone();
    assert_eq!(m.state.toasts.len(), 1);
    assert_eq!(m.state.toasts[0].detail, text);
}

#[test]
fn an_action_without_an_error_raises_no_toast() {
    let mut m = open_model();
    modal(&mut m, ModalMsg::OpenCreateStack);
    assert!(m.state.toasts.is_empty());
}
