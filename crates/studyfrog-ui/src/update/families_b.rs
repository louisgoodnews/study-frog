//! Exam, learning, explorer, backup, profile and agent messages.

use super::bridge::in_place;
use crate::effect::Effect;
use crate::msg::Msg;
use crate::state::State;

/// Exam, learning, explorer, backup, profile and agent messages.
pub(super) fn exam_learn_group(state: &mut State, msg: Msg) -> Vec<Effect> {
    match msg {
        Msg::MockExam(m) => in_place(state, |s| crate::setup::mock_exam::update(s, m)),
        Msg::Learn(m) => in_place(state, |s| crate::learn_editor::update(s, m)),
        Msg::Explorer(m) => in_place(state, |s| crate::explorer_ui::update(s, m)),
        Msg::Backup(m) => in_place(state, |s| crate::backup_ui::update(s, m)),
        Msg::Profile(m) => in_place(state, |s| crate::profile_ui::update(s, m)),
        Msg::Agent(m) => in_place(state, |s| crate::agent_ui::update(s, m)),
        _ => unreachable!("the router sends only this group's messages here"),
    }
}
