//! Runs an update that takes the state by value on the state held in place (TASK-0345).

use crate::effect::Effect;
use crate::state::State;

/// Hands the state to `by_value` and keeps the state it returns, so the caller holds it in place. The state is
/// moved out and back once, and the effects come back as they were.
pub(super) fn in_place(
    state: &mut State,
    by_value: impl FnOnce(State) -> (State, Vec<Effect>),
) -> Vec<Effect> {
    let result = by_value(std::mem::take(state));
    *state = result.0;
    result.1
}
