//! Moves the history cursor to an earlier or later place and opens it.

use super::{Place, go_msg, place_of, replay_item, replay_stack, set_replay};
use crate::effect::Effect;
use crate::state::{Screen, State};

/// Moves the history cursor to the entry at `index`, first saving pending edits when leaving a document.
pub(super) fn go(state: State, index: usize) -> (State, Vec<Effect>) {
    let mut state = state;
    let Some(place) = state.history.entries.get(index).cloned() else {
        return (state, Vec::new());
    };
    if place_of(&state).as_ref() == Some(&place) {
        state.history.at = index;
        return (state, Vec::new());
    }
    let (state, waiting) = crate::editor_save::flush_before(state, go_msg(index));
    if let Some(effects) = waiting {
        return (state, effects);
    }
    let mut state = state;
    state.history.at = index;
    state.history.skip = Some(place.clone());
    match place {
        Place::Screen(screen) => crate::nav::navigate(state, screen),
        Place::Stack(folder) => {
            let (mut state, effects) = crate::nav::navigate(state, Screen::Library);
            set_replay(&mut state, replay_stack(folder));
            (state, effects)
        }
        Place::Item(uid) => {
            set_replay(&mut state, replay_item(uid));
            (state, Vec::new())
        }
    }
}
