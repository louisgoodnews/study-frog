//! Adding a comment to the item in the rehearsal run, and asking the disk to store it.

use studyfrog_core::uid::Uid;

use crate::effect::Effect;
use crate::state::State;
use super::types::RehearsalEditEffect;

/// Add the draft comment to the item and ask the disk to store it; nothing is added when the draft is empty.
pub(super) fn submit_comment(state: &mut State, uid: Uid) -> Vec<Effect> {
    let Some(run) = &mut state.rehearse.run else {
        return Vec::new();
    };
    let text = run.comment_draft.trim().to_owned();
    if text.is_empty() {
        return Vec::new();
    }
    run.comment_draft.clear();
    let now = (state.now * 1000.0) as i64;
    let cid = format!("c_{}", now);
    let author = state.profiles.list.current.clone();
    let comment = studyfrog_core::comment::new_comment(cid, author, now, text);
    if let Some(run) = &mut state.rehearse.run
        && let Some(c) = run.content.get_mut(&uid)
    {
        c.comments.push(comment.clone());
    }
    vec![Effect::RehearsalEdit(RehearsalEditEffect::AppendComment(
        uid, comment,
    ))]
}
