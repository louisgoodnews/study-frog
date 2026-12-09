//! Setup and study-material messages (memory, games, bio, SRS, case, maths).

use super::bridge::in_place;
use crate::effect::Effect;
use crate::msg::Msg;
use crate::state::State;

/// Setup and study-material messages (memory, games, bio, SRS, case, maths).
pub(super) fn setup_group(state: &mut State, msg: Msg) -> Vec<Effect> {
    match msg {
        Msg::Memory(m) => in_place(state, |s| crate::setup::memory::update(s, m)),
        Msg::Phase2(m) => in_place(state, |s| crate::setup::games::update(s, m)),
        Msg::Bio(m) => in_place(state, |s| crate::setup::bio::update(s, m)),
        Msg::Srs(m) => in_place(state, |s| crate::app_settings_ui::srs(s, m)),
        Msg::Case(m) => in_place(state, |s| crate::setup::case::update(s, m)),
        Msg::Math(m) => in_place(state, |s| crate::setup::math::update(s, m)),
        _ => unreachable!("the router sends only this group's messages here"),
    }
}
