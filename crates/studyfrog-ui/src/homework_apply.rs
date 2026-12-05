//! The homework screen's state changes, applied in place (STORY-0167). Pure: effects are returned, not run.

use studyfrog_calendar::homework::HomeworkItem;
use studyfrog_core::civil::{Date, LocalTime};

use crate::effect::Effect;
use crate::homework_form::{apply as apply_edit, form_of, new_form};
use crate::homework_msg::{HomeworkEffect, HomeworkMsg, HomeworkUi};
use crate::state::State;

/// Replaces the screen's part of the planner with `ui`. Returns no effects.
pub(crate) fn set_ui(state: &mut State, homework_ui: HomeworkUi) -> Vec<Effect> {
    state.planner.homework_ui = homework_ui;
    Vec::new()
}

/// Replaces the items and the clock they were read at.
pub(crate) fn with_items(state: &mut State, items: Vec<HomeworkItem>, clock: LocalTime) {
    state.planner.homework = items;
    state.planner.homework_now = Some(clock);
}

/// The day a new item starts from: today on the last clock read.
fn today_of(state: &State) -> Date {
    state
        .planner
        .homework_now
        .map_or(state.planner.today, |now| now.date)
}

/// Wraps one homework effect as the list of app effects it produces.
pub(crate) fn effect(e: HomeworkEffect) -> Vec<Effect> {
    vec![Effect::Homework(e)]
}

/// Apply one homework screen message to the state in place and return its effects.
pub(crate) fn apply(state: &mut State, msg: HomeworkMsg) -> Vec<Effect> {
    let ui = state.planner.homework_ui.clone();
    match msg {
        HomeworkMsg::Tab(tab) => set_ui(state, HomeworkUi { tab, ..ui }),
        HomeworkMsg::Subject(subject) => set_ui(state, HomeworkUi { subject, ..ui }),
        HomeworkMsg::New => {
            let form = new_form(today_of(state));
            set_ui(
                state,
                HomeworkUi {
                    form: Some(form),
                    error: None,
                    ..ui
                },
            )
        }
        HomeworkMsg::EditItem(id) => {
            let form = state
                .planner
                .homework
                .iter()
                .find(|i| i.id == id)
                .map(form_of);
            match form {
                Some(form) => set_ui(
                    state,
                    HomeworkUi {
                        form: Some(form),
                        error: None,
                        confirm_delete: false,
                        ..ui
                    },
                ),
                None => Vec::new(),
            }
        }
        HomeworkMsg::Close => set_ui(
            state,
            HomeworkUi {
                form: None,
                error: None,
                confirm_delete: false,
                ..ui
            },
        ),
        HomeworkMsg::Edit(edit) => {
            let mut ui = ui;
            if let Some(form) = ui.form.as_mut() {
                apply_edit(form, edit);
            }
            set_ui(state, ui)
        }
        HomeworkMsg::Save => crate::homework_submit::save(state, ui),
        HomeworkMsg::Advance(id) => effect(HomeworkEffect::Advance(id)),
        HomeworkMsg::ToggleStep(id, index) => effect(HomeworkEffect::ToggleStep(id, index)),
        HomeworkMsg::AskDelete => set_ui(
            state,
            HomeworkUi {
                confirm_delete: true,
                ..ui
            },
        ),
        HomeworkMsg::KeepItem => set_ui(
            state,
            HomeworkUi {
                confirm_delete: false,
                ..ui
            },
        ),
        HomeworkMsg::Delete(id) => effect(HomeworkEffect::Delete(id)),
        HomeworkMsg::Deleted(Ok((items, clock))) | HomeworkMsg::Saved(Ok((items, clock))) => {
            with_items(state, items, clock);
            set_ui(
                state,
                HomeworkUi {
                    form: None,
                    error: None,
                    confirm_delete: false,
                    ..ui
                },
            )
        }
        HomeworkMsg::Deleted(Err(e)) => set_ui(
            state,
            HomeworkUi {
                error: Some(e),
                confirm_delete: false,
                ..ui
            },
        ),
        HomeworkMsg::Saved(Err(e)) => set_ui(
            state,
            HomeworkUi {
                error: Some(e),
                ..ui
            },
        ),
        HomeworkMsg::Changed(result) => crate::homework_submit::settle(state, ui, result),
    }
}
