//! Applies a console jobs message to a state the way the app does, and returns the state with its effects.
use studyfrog_ui::console_ui::jobs::JobsMsg;
use studyfrog_ui::effect::Effect;
use studyfrog_ui::state::State;

pub fn update(mut state: State, msg: JobsMsg) -> (State, Vec<Effect>) {
    let fx = studyfrog_ui::console_ui::jobs::update(&mut state, msg);
    (state, fx)
}
