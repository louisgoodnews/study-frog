//! Planner, homework, board, reading test, settings tabs and library messages.

use crate::effect::Effect;
use crate::msg::Msg;
use crate::state::State;

/// Planner, homework, board, reading test, settings tabs and library messages.
pub(super) fn study_group(state: State, msg: Msg) -> (State, Vec<Effect>) {
    match msg {
        Msg::Plan(m) => crate::planner::update(state, m),
        Msg::Homework(m) => crate::homework_update::update(state, m),
        Msg::Board(m) => crate::kanban::update(state, m),
        Msg::ReadingTest(m) => crate::reading_test::update(state, m),
        Msg::SettingsTab(m) => crate::app_settings_ui::update(state, m),
        Msg::Library(m) => crate::library_ui::update(state, m),
        _ => unreachable!("the router sends only this group's messages here"),
    }
}
