//! Handles a document that finished loading: the editor opens it, or reports why it could not.

use super::{editor_new, notice, previews};
use crate::effect::Effect;
use crate::effect::EffectBrowse;
use crate::model::ui_language::label_args;
use crate::state::{NoticeKind, Screen, State};
use studyfrog_core::uid::Uid;
use studyfrog_service::document::LoadedDoc;

/// Applies a loaded document to the editor: opens it, or keeps the user's own edits when they chose to.
pub(super) fn loaded(
    state: &mut State,
    uid: Uid,
    result: Result<LoadedDoc, String>,
) -> Vec<Effect> {
    let doc = match result {
        Ok(doc) => doc,
        Err(e) => {
            let text = label_args(&state.lang, "ui-editor-open-failed", &[("error", &e)]);
            notice(state, NoticeKind::Error, text);
            return Vec::new();
        }
    };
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
    state.editor = Some(Box::new(editor));
    state.screen = Screen::Editor;
    state.notice = None;
    if !kept {
        return vec![ask];
    }
    let mut effects = crate::editor_save::save(state);
    effects.push(ask);
    effects
}
