//! Folders, recall, help, exams, appearance and rehearsal editing messages.

use super::bridge::in_place;
use crate::effect::Effect;
use crate::msg::Msg;
use crate::state::State;

/// Folders, recall, help, exams, appearance and rehearsal editing messages.
pub(super) fn tools_group(state: &mut State, msg: Msg) -> Vec<Effect> {
    match msg {
        Msg::Folders(m) => in_place(state, |s| crate::folders_ui::update(s, m)),
        Msg::Recall(m) => in_place(state, |s| crate::recall_ui::update(s, m)),
        Msg::Help(m) => in_place(state, |s| crate::help_ui::update(s, m)),
        Msg::Exam(m) => in_place(state, |s| crate::exam_ui::update(s, m)),
        Msg::Appearance(m) => in_place(state, |s| crate::appearance_ui::update(s, m)),
        Msg::Language(m) => in_place(state, |s| crate::model::ui_language::update(s, m)),
        Msg::RehearsalEdit(m) => in_place(state, |s| crate::rehearsal_edit::update(s, m)),
        _ => unreachable!("the router sends only this group's messages here"),
    }
}
