//! Carrying on after a save finishes: the next save runs when edits were made meanwhile.

use super::save_in_place;
use crate::editor::is_dirty;
use crate::effect::Effect;
use crate::state::State;

/// After a save: save what was typed meanwhile, or do what was waiting for the file to be safe.
pub(super) fn carry_on_in_place(state: &mut State, more: bool) -> Vec<Effect> {
    let dirty = state.editor.as_ref().is_some_and(is_dirty);
    if dirty && more {
        return save_in_place(state);
    }
    let waiting = state.editor.as_mut().and_then(|e| e.after.take());
    match (dirty, waiting) {
        (false, Some(then)) => {
            state.replay = Some(then);
        }
        (_, waiting) => {
            if let Some(e) = &mut state.editor {
                e.after = waiting;
            }
        }
    }
    Vec::new()
}
