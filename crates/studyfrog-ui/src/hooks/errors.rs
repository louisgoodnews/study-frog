//! Error toasts: an error the user is shown also raises an error toast, so it is seen when the status bar or
//! the dialog is out of view. Pure: it reads and writes the state only.

use crate::modal_types::{Modal, Toast, ToastAction};
use crate::model::ui_language::label;
use crate::state::{NoticeKind, State};

/// The errors on screen: the open dialog's, then the status bar's when that is an error.
pub type Shown = (Option<String>, Option<String>);

/// The errors on screen now.
pub fn shown(state: &State) -> Shown {
    let dialog = match state.modal.as_ref() {
        Some(Modal::Create(form)) => form.error.clone(),
        Some(Modal::PdfExport(form)) => form.error.clone(),
        _ => None,
    };
    let status = state
        .notice
        .as_ref()
        .filter(|n| n.kind == NoticeKind::Error)
        .map(|n| n.text.clone());
    (dialog, status)
}

/// Raise an error toast for each error on screen that is new since `before`. An error that stays on screen
/// is not raised again; the same text shown again after it went away is.
pub fn track(before: &Shown, state: &mut State) {
    let now = shown(state);
    for text in [new_error(&before.0, &now.0), new_error(&before.1, &now.1)]
        .into_iter()
        .flatten()
    {
        state.toasts.push(Toast {
            title: label(&state.lang, "ui-modals-error-title").into_owned(),
            detail: text,
            action: ToastAction::Dismiss,
            expires_ms: None,
        });
    }
}

/// The text of `now` when it is set and differs from `before`.
fn new_error(before: &Option<String>, now: &Option<String>) -> Option<String> {
    now.clone().filter(|text| Some(text) != before.as_ref())
}
