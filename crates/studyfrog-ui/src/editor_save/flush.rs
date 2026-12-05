//! Flushes pending edits before another message runs, so nothing typed is lost.

use super::flush_before_in_place;
use crate::effect::Effect;
use crate::msg::Msg;
use crate::state::State;

/// Before leaving: when there is something unsaved or a save is running, save and then replay `then`.
/// `None` means there is nothing to wait for and the state is untouched; `Some` is the work to wait for.
pub fn flush_before(state: State, then: Msg) -> (State, Option<Vec<Effect>>) {
    let mut state = state;
    let waiting = flush_before_in_place(&mut state, then);
    (state, waiting)
}
