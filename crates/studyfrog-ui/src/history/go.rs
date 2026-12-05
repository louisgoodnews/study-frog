//! Moves the history cursor to an earlier or later place and opens it.

use super::{Place, go_msg, place_of, replay_item, replay_stack, set_replay};
use crate::effect::Effect;
use crate::state::{Screen, State};

/// Moves the history cursor to the entry at `index`, first saving pending edits when leaving a document.
pub(super) fn go_in_place(state: &mut State, index: usize) -> Vec<Effect> {
    let Some(place) = state.history.entries.get(index).cloned() else {
        return Vec::new();
    };
    if place_of(state).as_ref() == Some(&place) {
        state.history.at = index;
        return Vec::new();
    }
    if let Some(effects) = crate::editor_save::flush_before_in_place(state, go_msg(index)) {
        return effects;
    }
    state.history.at = index;
    state.history.skip = Some(place.clone());
    match place {
        Place::Screen(screen) => crate::nav::navigate_in_place(state, screen),
        Place::Stack(folder) => {
            let effects = crate::nav::navigate_in_place(state, Screen::Library);
            set_replay(state, replay_stack(folder));
            effects
        }
        Place::Item(uid) => {
            set_replay(state, replay_item(uid));
            Vec::new()
        }
    }
}
