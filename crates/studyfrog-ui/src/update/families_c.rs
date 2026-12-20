//! Classroom, wizard, prompts, PDF, diary and subject messages.

use crate::effect::Effect;
use crate::msg::Msg;
use crate::state::State;

/// Classroom, wizard, prompts, PDF, diary and subject messages.
pub(super) fn people_group(state: &mut State, msg: Msg) -> Vec<Effect> {
    match msg {
        Msg::Classroom(m) => crate::classroom_ui::update(state, m),
        Msg::Wizard(m) => crate::view::wizard::update::update(state, m),
        Msg::Prompts(m) => crate::prompts_ui::update(state, m),
        Msg::PromptFile(m) => crate::prompt_file::update(state, m),
        Msg::Pdf(m) => crate::pdf_ui::update(state, m),
        Msg::Diary(m) => crate::diary_ui::update_diary(state, m),
        Msg::Subjects(m) => crate::subjects_ui::update(state, m),
        _ => unreachable!("the router sends only this group's messages here"),
    }
}
