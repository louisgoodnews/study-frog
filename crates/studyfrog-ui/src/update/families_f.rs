//! Folders, recall, help, exams, appearance and rehearsal editing messages.

use crate::effect::Effect;
use crate::msg::Msg;
use crate::state::State;

/// Folders, recall, help, exams, appearance and rehearsal editing messages.
pub(super) fn tools_group(state: State, msg: Msg) -> (State, Vec<Effect>) {
    match msg {
        Msg::Folders(m) => crate::folders_ui::update(state, m),
        Msg::Recall(m) => crate::recall_ui::update(state, m),
        Msg::Help(m) => crate::help_ui::update(state, m),
        Msg::Exam(m) => crate::exam_ui::update(state, m),
        Msg::Appearance(m) => crate::appearance_ui::update(state, m),
        Msg::Language(m) => crate::model::ui_language::update(state, m),
        Msg::RehearsalEdit(m) => crate::rehearsal_edit::update(state, m),
        _ => unreachable!("the router sends only this group's messages here"),
    }
}
