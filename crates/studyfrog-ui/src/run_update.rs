//! Update logic of a rehearsal run. The pure engine (`step`) is called right here; the shell only
//! supplies the time (`State::now`) and executes the effects that save progress. The state changes are made
//! in place by `apply`, `engine` and `choice_apply`.
use studyfrog_rehearsal::input::Action;
use studyfrog_rehearsal::learn_graph::LearnGraph;

use crate::effect::Effect;
use crate::msg::Msg;
use crate::msg::rehearsal::StartedRun;
use crate::state::State;

mod apply;
pub(crate) mod choice;
mod choice_apply;
pub(crate) mod convert;
mod engine;
mod status;
mod timing;

pub use status::{awaiting_rating, awaiting_reveal, is_over};

/// Shows `text` as an error notice and returns the state with no effects.
pub(crate) fn error(state: &mut State, text: impl Into<String>) -> Vec<Effect> {
    apply::set_error(state, text);
    Vec::new()
}

/// Handle the run messages, changing the state in place.
pub fn update(state: &mut State, msg: Msg) -> Vec<Effect> {
    apply::apply(state, msg)
}

/// Feed one action to the engine, in place. See `engine::act_in_place`.
pub(crate) fn act(state: &mut State, action: Action) -> Vec<Effect> {
    engine::act_in_place(state, action)
}

/// Show a new run and start it, in place. See `engine::begin_run_in_place`.
pub(crate) fn begin_run(
    state: &mut State,
    started: StartedRun,
    learn: Option<LearnGraph>,
) -> Vec<Effect> {
    engine::begin_run_in_place(state, started, learn)
}
