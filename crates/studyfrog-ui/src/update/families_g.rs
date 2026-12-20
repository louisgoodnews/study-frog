//! Canvas, matching and report messages.

use crate::effect::Effect;
use crate::msg::{Msg, MsgReports};
use crate::state::State;

/// Canvas, matching and report messages.
pub(super) fn canvas_group(state: &mut State, msg: Msg) -> Vec<Effect> {
    match msg {
        Msg::Canvas(m) => crate::canvas_ui::update(state, m),
        Msg::Match(m) => crate::match_ui::update(state, m),
        Msg::Reports(MsgReports::ReportsBuilt(result)) => crate::reports::built(state, result),
        Msg::Reports(MsgReports::AchievementsChecked(result)) => {
            crate::achievements::checked(state, result)
        }
        Msg::Reports(MsgReports::FormatSuggested(run, result)) => {
            crate::run_results::suggestion_arrived(state, run, result)
        }
        _ => unreachable!("the router sends only this group's messages here"),
    }
}
