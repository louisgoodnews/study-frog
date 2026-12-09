//! Planner, homework, board, reading test, settings tabs and library messages.

use super::bridge::in_place;
use crate::effect::Effect;
use crate::msg::Msg;
use crate::state::State;

/// Planner, homework, board, reading test, settings tabs and library messages.
pub(super) fn study_group(state: &mut State, msg: Msg) -> Vec<Effect> {
    match msg {
        Msg::Plan(m) => in_place(state, |s| crate::planner::update(s, m)),
        Msg::Homework(m) => in_place(state, |s| crate::homework_update::update(s, m)),
        Msg::Board(m) => in_place(state, |s| crate::kanban::update(s, m)),
        Msg::ReadingTest(m) => in_place(state, |s| crate::reading_test::update(s, m)),
        Msg::SettingsTab(m) => in_place(state, |s| crate::app_settings_ui::update(s, m)),
        Msg::Library(m) => in_place(state, |s| crate::library_ui::update(s, m)),
        _ => unreachable!("the router sends only this group's messages here"),
    }
}
