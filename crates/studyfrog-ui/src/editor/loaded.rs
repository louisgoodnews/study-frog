//! Handles a document that finished loading: the editor opens it, or reports why it could not.

use super::{Editor, editor_new, keep_mine, notice, previews};
use crate::effect::Effect;
use crate::effect::EffectBrowse;
use crate::state::{NoticeKind, Screen, State};
use studyfrog_core::uid::Uid;
use studyfrog_service::document::LoadedDoc;

/// Applies a loaded document to the editor: opens it, or keeps the user's own edits when they chose to.
pub(super) fn loaded(
    state: State,
    uid: Uid,
    result: Result<LoadedDoc, String>,
) -> (State, Vec<Effect>) {
    match result {
        Ok(doc) => {
            let mut editor = editor_new(doc, uid);
            let mine = state
                .editor
                .as_ref()
                .filter(|e| e.uid == uid && e.keep_mine)
                .map(|e| e.form.clone());
            let kept = mine.is_some();
            if let Some(form) = mine {
                editor.previews = previews(&form);
                (editor.form, editor.dirty_since) = (form, Some(state.wall_ms));
            }
            let ask = Effect::Browse(EffectBrowse::LoadBacklinks(uid, editor.form.title.clone()));
            let state = State {
                editor: Some(editor),
                screen: Screen::Editor,
                notice: None,
                ..state
            };
            if !kept {
                return (state, vec![ask]);
            }
            let (state, mut effects) = crate::editor_save::save(state);
            effects.push(ask);
            (state, effects)
        }
        Err(e) => notice(state, NoticeKind::Error, format!("Could not open it: {e}")),
    }
}
