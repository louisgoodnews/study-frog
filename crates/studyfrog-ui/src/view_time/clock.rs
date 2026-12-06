use super::limits::{IDLE_SECS, MAX_STEP_SECS};

use crate::editor::is_dirty;
use crate::effect::Effect;
use crate::state::State;

/// Input happened: the user is here.
pub fn activity(state: State) -> (State, Vec<Effect>) {
    let mut state = state;
    let now = state.now;
    if let Some(t) = &mut state.view {
        t.last_input = now;
    }
    (state, Vec::new())
}

/// A tick passed: add the time since the last one if the user is not idle, and notice edits.
pub fn tick(state: &mut State) {
    let now = state.now;
    let edited = state
        .editor
        .as_ref()
        .zip(state.view.as_ref())
        .is_some_and(|(e, t)| is_dirty(e) || e.hash != t.opened_hash);
    if let Some(t) = &mut state.view {
        let step = (now - t.last_tick).clamp(0.0, MAX_STEP_SECS);
        if now - t.last_input <= IDLE_SECS {
            t.active += step;
        }
        t.last_tick = now;
        t.edited |= edited;
    }
}
