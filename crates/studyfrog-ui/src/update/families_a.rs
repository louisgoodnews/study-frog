//! Setup and study-material messages (memory, games, bio, SRS, case, maths).

use crate::effect::Effect;
use crate::msg::Msg;
use crate::state::State;

/// Setup and study-material messages (memory, games, bio, SRS, case, maths).
pub(super) fn setup_group(state: State, msg: Msg) -> (State, Vec<Effect>) {
    match msg {
        Msg::Memory(m) => crate::setup::memory::update(state, m),
        Msg::Phase2(m) => crate::setup::games::update(state, m),
        Msg::Bio(m) => crate::setup::bio::update(state, m),
        Msg::Srs(m) => crate::app_settings_ui::srs(state, m),
        Msg::Case(m) => crate::setup::case::update(state, m),
        Msg::Math(m) => crate::setup::math::update(state, m),
        _ => unreachable!("the router sends only this group's messages here"),
    }
}
