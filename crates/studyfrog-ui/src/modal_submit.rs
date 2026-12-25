//! Submitting the create dialog, and taking the result of the create. Both work on the state in place.
use studyfrog_service::create_more::NewKind;

use crate::browse::reload;
use crate::effect::{Effect, EffectPlanner};
use crate::modal_apply::with_form;
use crate::modal_types::{CreateForm, CreateOutcome, Modal, problem};
use crate::model::ui_language::{label, label_args};
use crate::state::{Notice, NoticeKind, Screen, Selection, State};

/// Checks the create form and starts its work, or shows why it cannot be made.
pub(crate) fn submit(state: &mut State) -> Vec<Effect> {
    let Some(Modal::Create(form)) = state.modal.clone() else {
        return Vec::new();
    };
    if form.busy {
        return Vec::new();
    }
    if let Some(why) = problem(&form) {
        let key = match why {
            "The due date must look like 2026-12-31." => Some("ui-modals-create-bad-due-date"),
            "Give it a title." => Some("ui-modals-create-need-title"),
            "A card needs a front and a back." => Some("library-browse-card-needs-both"),
            "A question needs a prompt and a reference answer." => {
                Some("ui-modals-create-need-question")
            }
            "Choose the stack it goes into." => Some("ui-modals-create-need-stack"),
            _ => None,
        };
        let text = key.map_or_else(|| why.to_owned(), |k| label(&state.lang, k).into_owned());
        return with_form(state, |f| CreateForm {
            error: Some(text),
            ..f
        });
    }
    if form.kind == NewKind::Stack && !form.is_stack {
        let effect = Effect::StackMark(crate::stack_mark_ui::StackMarkEffect::CreateFolder {
            parent: form.parent.clone(),
            name: form.title.trim().to_owned(),
        });
        with_form(state, busy);
        return vec![effect];
    }
    let effect = Effect::Import(crate::modal_form::create_effect(&form));
    with_form(state, busy);
    vec![effect]
}

/// The create form while its work runs.
fn busy(f: CreateForm) -> CreateForm {
    CreateForm {
        busy: true,
        error: None,
        ..f
    }
}

/// Takes the result of the create: the notice, the new stack to show, and the form to keep or close.
pub(crate) fn created(
    state: &mut State,
    result: Result<Box<CreateOutcome>, String>,
) -> Vec<Effect> {
    let Some(Modal::Create(form)) = state.modal.clone() else {
        return Vec::new();
    };
    match result {
        Err(e) => with_form(state, |f| CreateForm {
            busy: false,
            error: Some(e),
            ..f
        }),
        Ok(outcome) => {
            let CreateOutcome {
                info,
                created,
                warnings,
            } = *outcome;
            let notice = Some(match warnings.first() {
                Some(w) => Notice {
                    kind: NoticeKind::Error,
                    text: label_args(
                        &state.lang,
                        "ui-modals-create-warn",
                        &[("title", &created.title), ("warning", w)],
                    ),
                },
                None => Notice {
                    kind: NoticeKind::Info,
                    text: label_args(
                        &state.lang,
                        "ui-modals-create-ok",
                        &[("title", &created.title)],
                    ),
                },
            });
            let text = notice.as_ref().map(|n| n.text.clone());
            let link = created.uid.zip(text).map(|(uid, t)| (t, uid));
            let new_stack = (form.kind == NewKind::Stack && !form.another)
                .then(|| created.path.trim_end_matches("/_stack.md").to_owned());
            state.vault = Some(info);
            state.notice = notice;
            state.notice_link = link;
            state.modal = if form.another {
                Some(Modal::Create(CreateForm {
                    title: String::new(),
                    text: String::new(),
                    answer: String::new(),
                    busy: false,
                    error: None,
                    ..form
                }))
            } else {
                None
            };
            if let Some(folder) = new_stack {
                state.browser.selection = Selection::Stack(folder);
                state.screen = Screen::Library;
            }
            let mut effects = reload(&state.browser.selection);
            effects.extend([
                Effect::Planner(EffectPlanner::LoadBoard),
                Effect::Planner(EffectPlanner::LoadSessions),
            ]);
            effects
        }
    }
}
