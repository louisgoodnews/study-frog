//! Canvas, matching and report messages.

use super::bridge::in_place;
use crate::effect::Effect;
use crate::msg::{Msg, MsgReports};
use crate::state::State;

/// Canvas, matching and report messages.
pub(super) fn canvas_group(state: &mut State, msg: Msg) -> Vec<Effect> {
    match msg {
        Msg::Canvas(m) => in_place(state, |s| crate::canvas_ui::update(s, m)),
        Msg::Match(m) => in_place(state, |s| crate::match_ui::update(s, m)),
        Msg::Reports(MsgReports::ReportsBuilt(result)) => {
            in_place(state, |s| crate::reports::built(s, result))
        }
        Msg::Reports(MsgReports::AchievementsChecked(result)) => {
            in_place(state, |s| crate::achievements::checked(s, result))
        }
        _ => unreachable!("the router sends only this group's messages here"),
    }
}
