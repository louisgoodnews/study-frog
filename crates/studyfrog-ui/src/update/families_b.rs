//! Exam, learning, explorer, backup, profile and agent messages.

use crate::effect::Effect;
use crate::msg::Msg;
use crate::state::State;

/// Exam, learning, explorer, backup, profile and agent messages.
pub(super) fn exam_learn_group(state: &mut State, msg: Msg) -> Vec<Effect> {
    match msg {
        Msg::MockExam(m) => crate::setup::mock_exam::update(state, m),
        Msg::Learn(m) => crate::learn_editor::update(state, m),
        Msg::Explorer(m) => crate::explorer_ui::update(state, m),
        Msg::Backup(m) => crate::backup_ui::update(state, m),
        Msg::Trash(m) => crate::trash_ui::update(state, m),
        Msg::Profile(m) => crate::profile_ui::update(state, m),
        Msg::Agent(m) => crate::agent_ui::update(state, m),
        _ => unreachable!("the router sends only this group's messages here"),
    }
}
