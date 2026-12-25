//! Handling finished picture edits and replacing references in the open item (EPIC-094 slice 4). Pure.

use crate::effect::Effect;
use crate::model::ui_language::label_args;
use crate::state::{Notice, NoticeKind, State};

/// Formats the notice when a copy is saved, using the catalogue when built and an English fallback otherwise.
fn saved_notice(state: &State, new_rel: &str) -> String {
    label_args(&state.lang, "picture-edited-notice", &[("path", new_rel)])
}

/// Handles a finished picture edit or annotation: sets the status notice and remembers the copy for an open editor.
pub fn picture_edited(
    state: &mut State,
    old_rel: String,
    result: Result<String, String>,
) -> Vec<Effect> {
    match result {
        Ok(new_rel) => {
            state.notice = Some(Notice {
                kind: NoticeKind::Info,
                text: saved_notice(state, &new_rel),
            });
            state.picture_edit.pending_edited_picture =
                state.editor.is_some().then_some((old_rel, new_rel));
        }
        Err(e) => {
            state.notice = Some(Notice {
                kind: NoticeKind::Error,
                text: e,
            });
        }
    }
    Vec::new()
}

/// Replaces `old_rel` with `new_rel` in the open item's fields, rebuilds its previews, and clears the pending copy.
pub fn use_edited_copy(state: &mut State) -> Vec<Effect> {
    let Some((old_rel, new_rel)) = state.picture_edit.pending_edited_picture.take() else {
        return Vec::new();
    };
    crate::editor_edit::replace_picture_path(state, &old_rel, &new_rel)
}
