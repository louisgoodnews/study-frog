//! The mock exam update, taken by value for the tests that chain its messages.

use studyfrog_ui::effect::Effect;
use studyfrog_ui::setup::mock_exam::{MockExamMsg, update as update_in_place};
use studyfrog_ui::state::State;

/// Applies one mock exam message to the state and returns the state with its effects.
pub fn update(mut state: State, msg: MockExamMsg) -> (State, Vec<Effect>) {
    let fx = update_in_place(&mut state, msg);
    (state, fx)
}
