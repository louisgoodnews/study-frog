//! Diary messages: the prompt messages call their own module by value, the rest are applied in place.

use crate::diary_msg::DiaryMsg;
use crate::effect::Effect;
use crate::state::State;

/// Update diary state in response to a [`DiaryMsg`]. Every message is applied in place.
pub fn update_diary(state: State, msg: DiaryMsg) -> (State, Vec<Effect>) {
    let mut state = state;
    let fx = apply(&mut state, msg);
    (state, fx)
}

/// Routes a diary message: prompt messages go to the prompt module, all others to `diary_apply`.
fn apply(state: &mut State, msg: DiaryMsg) -> Vec<Effect> {
    match msg {
        DiaryMsg::PromptRating(scale, val) => crate::diary_prompt::update_rating(state, scale, val),
        DiaryMsg::PromptNote(note) => crate::diary_prompt::update_note(state, note),
        DiaryMsg::PromptSkip => crate::diary_prompt::update_skip(state),
        DiaryMsg::PromptSubmit => crate::diary_prompt::update_submit(state),
        DiaryMsg::PromptExpand => crate::diary_prompt::update_expand(state),
        msg => crate::diary_apply::apply(state, msg),
    }
}
