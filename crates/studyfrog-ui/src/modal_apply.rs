//! The modal dialogs' state changes, applied in place. Submitting the create dialog and its result are in
//! `modal_submit.rs`; the messages that call other modules by value are routed in `modal.rs`.
use studyfrog_service::create_more::NewKind;

use crate::effect::{Effect, EffectImport};
use crate::modal_form::{form_new, refresh_complexity, toggled};
use crate::modal_types::{CreateForm, Field, Modal, ModalMsg};
use crate::state::State;

/// Replaces the create form with `f`'s result, if a create dialog is open. Returns no effects.
pub(crate) fn with_form(
    state: &mut State,
    f: impl FnOnce(CreateForm) -> CreateForm,
) -> Vec<Effect> {
    if let Some(Modal::Create(form)) = &state.modal {
        let next = f(form.clone());
        state.modal = Some(Modal::Create(next));
    }
    Vec::new()
}

/// Applies one modal message to the state in place and returns its effects. The stack mark messages go to
/// `modal_mark.rs`.
pub(crate) fn apply(state: &mut State, msg: ModalMsg) -> Vec<Effect> {
    match msg {
        ModalMsg::OpenCreate => {
            let fx = if state.complexity_profile.is_none() {
                vec![Effect::Import(EffectImport::LoadComplexityProfile)]
            } else {
                Vec::new()
            };
            let form = form_new(state, None);
            state.modal = Some(Modal::Create(form));
            fx
        }
        ModalMsg::ComplexityProfileLoaded(profile) => {
            state.complexity_profile = profile;
            let prof = state.complexity_profile.clone();
            with_form(state, |f| refresh_complexity(f, prof.as_ref()))
        }
        ModalMsg::DismissComplexityWarning => with_form(state, |f| CreateForm {
            complexity_warning: None,
            complexity_dismissed: true,
            ..f
        }),
        ModalMsg::OpenCreateStack => {
            let form = form_new(state, Some(NewKind::Stack));
            state.modal = Some(Modal::Create(form));
            Vec::new()
        }
        ModalMsg::OpenVault => {
            state.modal = Some(Modal::Vault);
            Vec::new()
        }
        ModalMsg::OpenImport => {
            state.modal = Some(Modal::Import);
            Vec::new()
        }
        ModalMsg::SetKind(kind) => with_form(state, |f| CreateForm {
            kind,
            error: None,
            ..f
        }),
        ModalMsg::Edit(field, text) => {
            let prof = state.complexity_profile.clone();
            with_form(state, |mut f| {
                match field {
                    Field::Title => f.title = text,
                    Field::Text => f.text = text,
                    Field::Answer => f.answer = text,
                    Field::Hint => f.hint = text,
                    Field::Tags => f.tags = text,
                    Field::Due => f.due = text,
                }
                if field != Field::Tags {
                    f.error = None;
                }
                refresh_complexity(f, prof.as_ref())
            })
        }
        ModalMsg::SetParent(parent) => with_form(state, |f| CreateForm {
            parent,
            error: None,
            ..f
        }),
        ModalMsg::SetAlsoIn(also_in) => with_form(state, |f| CreateForm {
            also_in,
            error: None,
            ..f
        }),
        ModalMsg::SetAnother(another) => with_form(state, |f| CreateForm { another, ..f }),
        ModalMsg::SetPriority(priority) => with_form(state, |f| CreateForm { priority, ..f }),
        ModalMsg::SetDifficulty(difficulty) => with_form(state, |f| CreateForm { difficulty, ..f }),
        ModalMsg::ToggleReminder(m) => with_form(state, |f| CreateForm {
            reminders: toggled(&f.reminders, m),
            ..f
        }),
        ModalMsg::Submit => crate::modal_submit::submit(state),
        ModalMsg::Created(result) => crate::modal_submit::created(state, result),
        ModalMsg::ToastDismissed(i) => {
            if i < state.toasts.len() {
                state.toasts.remove(i);
            }
            Vec::new()
        }
        ModalMsg::Close => crate::modal_discard::close(state),
        ModalMsg::KeepEditing => crate::modal_discard::keep_editing(state),
        ModalMsg::Discard => crate::modal_discard::discard(state),
        other => crate::modal_mark::apply(state, other),
    }
}
