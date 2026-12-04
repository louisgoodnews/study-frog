//! Saving the homework form and taking the result of a background change (STORY-0167).

use studyfrog_core::uid::Uid;

use crate::effect::Effect;
use crate::homework_apply::{effect, set_ui, with_items};
use crate::homework_form::to_item;
use crate::homework_msg::{HomeworkEffect, HomeworkResult, HomeworkUi};
use crate::state::State;

/// Placeholder id for a new item; the worker assigns the real one.
const NEW_ID: Uid = Uid(0);

/// Checks the form and asks the worker to save the item, or shows why it cannot be saved.
pub(crate) fn save(state: &mut State, ui: HomeworkUi) -> Vec<Effect> {
    let Some(form) = ui.form.as_ref() else {
        return Vec::new();
    };
    match to_item(form, NEW_ID) {
        Ok(item) => {
            let existing = form.existing;
            state.planner.homework_ui = ui.clone();
            effect(HomeworkEffect::Save { existing, item })
        }
        Err(e) => set_ui(
            state,
            HomeworkUi {
                error: Some(e),
                ..ui
            },
        ),
    }
}

/// Takes the result of a background change: the items, or the error.
pub(crate) fn settle(state: &mut State, ui: HomeworkUi, result: HomeworkResult) -> Vec<Effect> {
    match result {
        Ok((items, clock)) => {
            with_items(state, items, clock);
            set_ui(state, HomeworkUi { error: None, ..ui })
        }
        Err(e) => set_ui(
            state,
            HomeworkUi {
                error: Some(e),
                ..ui
            },
        ),
    }
}
