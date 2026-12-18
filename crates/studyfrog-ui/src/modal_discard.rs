//! Closing the Create dialog without losing what the user wrote: it asks first when something is written. Works on the
//! state in place.

use studyfrog_core::event::Difficulty;
use studyfrog_core::priority::Priority;

use crate::effect::Effect;
use crate::modal::{CreateForm, Modal};
use crate::state::State;

/// Whether the user wrote or changed something in the form (the kind and the parent stack do not count:
/// they are choices, not content).
pub fn is_dirty(f: &CreateForm) -> bool {
    let blank = |s: &str| s.trim().is_empty();
    !(blank(&f.title) && blank(&f.text) && blank(&f.answer) && blank(&f.tags) && blank(&f.due))
        || f.priority != Priority::Medium
        || f.difficulty != Difficulty::Difficult
        || f.reminders != [1440]
}

/// Sets or clears the discard confirmation on the open create form, leaving the form otherwise unchanged.
fn ask(state: &mut State, on: bool) -> Vec<Effect> {
    if let Some(Modal::Create(f)) = &state.modal {
        let next = CreateForm {
            confirm_discard: on,
            ..f.clone()
        };
        state.modal = Some(Modal::Create(next));
    }
    Vec::new()
}

/// Close the dialog: at once when nothing is written, else ask; asking again (Escape, the close button)
/// withdraws the question.
pub fn close(state: &mut State) -> Vec<Effect> {
    let (asked, dirty, busy) = match &state.modal {
        Some(Modal::Create(f)) => (f.confirm_discard, is_dirty(f), f.busy),
        _ => (false, false, false),
    };
    if asked {
        ask(state, false)
    } else if !busy && dirty {
        ask(state, true)
    } else {
        discard(state)
    }
}

/// 'Keep editing': go back to the form.
pub fn keep_editing(state: &mut State) -> Vec<Effect> {
    ask(state, false)
}

/// 'Discard': close the dialog and lose what was written.
pub fn discard(state: &mut State) -> Vec<Effect> {
    state.modal = None;
    Vec::new()
}
