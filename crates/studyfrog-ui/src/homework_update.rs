//! The homework screen's transitions (STORY-0167). Pure: effects are returned, not run.
//! The state changes are applied in place in `homework_apply.rs`.

use crate::effect::Effect;
use crate::homework_apply::apply;
use crate::homework_msg::HomeworkMsg;
use crate::state::State;

/// Apply one homework screen message.
pub fn update(state: State, msg: HomeworkMsg) -> (State, Vec<Effect>) {
    let mut state = state;
    let fx = apply(&mut state, msg);
    (state, fx)
}
