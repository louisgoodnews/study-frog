//! Applies a match message to a state the way the app does, and returns the state with its effects.
use studyfrog_ui::effect::Effect;
use studyfrog_ui::match_ui::MatchMsg;
use studyfrog_ui::state::State;

pub fn update(mut state: State, msg: MatchMsg) -> (State, Vec<Effect>) {
    let fx = studyfrog_ui::match_ui::update(&mut state, msg);
    (state, fx)
}
