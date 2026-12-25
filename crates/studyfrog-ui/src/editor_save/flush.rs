//! Saving before leaving the editor or opening another item: unsaved edits are saved first, and the action is queued.
use super::notice_in_place;
use super::save;
use crate::editor::is_dirty;
use crate::effect::Effect;
use crate::model::ui_language::label;
use crate::msg::Msg;
use crate::state::{NoticeKind, State};

/// Saves unsaved edits, queuing `then` to run after the save. `None` means nothing was pending.
/// On a conflict it shows an error notice, queues nothing and returns no effects.
pub(crate) fn flush_before_in_place(state: &mut State, then: Msg) -> Option<Vec<Effect>> {
    let busy = state
        .editor
        .as_ref()
        .is_some_and(|e| is_dirty(e) || e.saving.is_some());
    if !busy {
        return None;
    }
    if state.editor.as_ref().is_some_and(|e| e.conflict) {
        let why = label(&state.lang, "ui-editor-conflict-flush").into_owned();
        notice_in_place(state, NoticeKind::Error, &why);
        return Some(Vec::new());
    }
    if let Some(e) = &mut state.editor {
        e.after = Some(Box::new(then));
    }
    Some(save(state))
}
