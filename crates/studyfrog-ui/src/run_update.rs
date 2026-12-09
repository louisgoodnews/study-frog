//! Update logic of a rehearsal run. The pure engine (`step`) is called right here; the shell only
//! supplies the time (`State::now`) and executes the effects that save progress. The state changes are made
//! in place by `apply`, `engine` and `choice_apply`. `update`, `act`, `begin_run` and `error` keep the by-value
//! entry points for the callers not yet converted.
use studyfrog_rehearsal::input::Action;
use studyfrog_rehearsal::learn_graph::LearnGraph;

use crate::effect::Effect;
use crate::msg::Msg;
use crate::msg::rehearsal::StartedRun;
use crate::state::State;

mod apply;
pub(crate) mod choice;
mod choice_apply;
mod engine;
mod status;
mod timing;

pub use status::{awaiting_rating, awaiting_reveal, is_over};

/// Shows `text` as an error notice and returns the state with no effects.
pub(crate) fn error(mut state: State, text: impl Into<String>) -> (State, Vec<Effect>) {
    apply::set_error(&mut state, text);
    (state, Vec::new())
}

/// Handle the run messages.
pub fn update(mut state: State, msg: Msg) -> (State, Vec<Effect>) {
    let effects = apply::apply(&mut state, msg);
    (state, effects)
}

/// Feed one action to the engine, by value. See `engine::act_in_place`.
pub(crate) fn act(mut state: State, action: Action) -> (State, Vec<Effect>) {
    let effects = engine::act_in_place(&mut state, action);
    (state, effects)
}

/// Show a new run and start it, by value. See `engine::begin_run_in_place`.
pub(crate) fn begin_run(
    mut state: State,
    started: StartedRun,
    learn: Option<LearnGraph>,
) -> (State, Vec<Effect>) {
    let effects = engine::begin_run_in_place(&mut state, started, learn);
    (state, effects)
}
