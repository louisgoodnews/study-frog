//! The pure update function: `(State, Msg) -> (State, Vec<Effect>)`. No I/O, no clock, no egui.

use crate::effect::Effect;
use crate::msg::Msg;
use crate::state::State;

mod bridge;
mod browse;
mod families_a;
mod families_b;
mod families_c;
mod families_d;
mod families_e;
mod families_f;
mod families_g;
mod import;
mod rehearsal;
mod route;
mod vault;

/// Advance the state by one message. Every new notice also goes to the notification list.
pub fn update(mut state: State, msg: Msg) -> (State, Vec<Effect>) {
    let effects = crate::hooks::around(&mut state, msg, step);
    (state, effects)
}

/// Sends the message to the group that handles it. There are no match arms here: each arm reserves its own
/// stack space in a debug build, which overflowed the first frame (BUG-0064).
fn step(state: &mut State, msg: Msg) -> Vec<Effect> {
    let group = route::route(&msg);
    group(state, msg)
}
