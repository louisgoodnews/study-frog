//! Classroom, wizard, prompts, PDF, diary and subject messages.

use super::bridge::in_place;
use crate::effect::Effect;
use crate::msg::Msg;
use crate::state::State;

/// Classroom, wizard, prompts, PDF, diary and subject messages.
pub(super) fn people_group(state: &mut State, msg: Msg) -> Vec<Effect> {
    match msg {
        Msg::Classroom(m) => in_place(state, |s| crate::classroom_ui::update(s, m)),
        Msg::Wizard(m) => in_place(state, |s| crate::view::wizard::update::update(s, m)),
        Msg::Prompts(m) => in_place(state, |s| crate::prompts_ui::update(s, m)),
        Msg::Pdf(m) => in_place(state, |s| crate::pdf_ui::update(s, m)),
        Msg::Diary(m) => in_place(state, |s| crate::diary_ui::update_diary(s, m)),
        Msg::Subjects(m) => in_place(state, |s| crate::subjects_ui::update(s, m)),
        _ => unreachable!("the router sends only this group's messages here"),
    }
}
