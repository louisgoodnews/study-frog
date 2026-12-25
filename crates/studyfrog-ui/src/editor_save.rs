//! Saving the open document by itself (TASK-0200). Pure.
//!
//! An edit is saved when the user finishes a token (typed a whitespace or line break), when something other
//! than text changed, or at the latest [`SAVE_AFTER_MS`] after the first unsaved edit. A pause alone saves
//! nothing. At most one save runs; edits made meanwhile are saved right after it. Leaving the editor, opening
//! another item and exiting save first and then carry on ([`flush_before_in_place`]).
use crate::edit_form::apply_form;
use crate::editor::is_dirty;
use crate::effect::{Effect, EffectEditor};
use crate::model::ui_language::label_args;
use crate::state::{Notice, NoticeKind, State};
use studyfrog_service::document::Saved;

/// Carrying on after a save finishes.
mod carry_on;
use carry_on::carry_on_in_place;

/// Saving before another screen or item opens.
mod flush;
pub(crate) use flush::flush_before_in_place;

/// Token completion checks for the editor's save flow.
pub mod token;

/// Unsaved text is saved at the latest this long after the first edit, in milliseconds.
pub const SAVE_AFTER_MS: i64 = 5_000;
/// The start of the service's refusal when the file changed outside StudyFrog.
const CONFLICT_MARK: &str = "was changed outside StudyFrog";

/// Sets the notice; there is no effect to ask for.
fn notice_in_place(state: &mut State, kind: NoticeKind, text: impl Into<String>) {
    state.notice = Some(Notice {
        kind,
        text: text.into(),
    });
}

/// Save now, or right after the save that is running. Starts a save of the open document if it is unsaved; while a
/// save runs, it asks for another save after it.
pub fn save(state: &mut State) -> Vec<Effect> {
    let Some(e) = &state.editor else {
        return Vec::new();
    };
    if !is_dirty(e) {
        return Vec::new();
    }
    if e.saving.is_some() {
        if let Some(e) = &mut state.editor {
            e.again = true;
        }
        return Vec::new();
    }
    match apply_form(&e.doc, &e.form) {
        Ok(doc) => {
            let effect = Effect::Editor(EffectEditor::SaveDocument {
                path: e.path.clone(),
                doc: doc.clone(),
                hash: e.hash,
            });
            if let Some(e) = &mut state.editor {
                e.saving = Some((doc, e.form.clone()));
            }
            vec![effect]
        }
        Err(reason) => {
            notice_in_place(state, NoticeKind::Error, reason);
            Vec::new()
        }
    }
}

/// Note that the form changed: start the clock of the first unsaved edit, or stop it when nothing differs, and save
/// at once when the edit is finished.
pub fn edited(state: &mut State, finished: bool) -> Vec<Effect> {
    let now = state.wall_ms;
    let Some(e) = &mut state.editor else {
        return Vec::new();
    };
    if !is_dirty(e) {
        e.dirty_since = None;
        return Vec::new();
    }
    e.dirty_since.get_or_insert(now);
    if finished && !e.conflict {
        save(state)
    } else {
        Vec::new()
    }
}

/// The once-a-second check for the 5 second limit and for the retry of a failed save. Saves when the unsaved
/// edit is older than `SAVE_AFTER_MS`, no save is running and there is no conflict.
pub fn tick_in_place(state: &mut State) -> Vec<Effect> {
    let now = state.wall_ms;
    let due = state.editor.as_ref().is_some_and(|e| {
        is_dirty(e)
            && e.saving.is_none()
            && !e.conflict
            && e.dirty_since.is_some_and(|t| now - t >= SAVE_AFTER_MS)
    });
    if due { save(state) } else { Vec::new() }
}

/// The answer of a save: success adopts the saved document and hash, failure keeps the error and any conflict.
pub fn saved(state: &mut State, result: Result<Saved, String>) -> Vec<Effect> {
    let now = state.wall_ms;
    let Some(e) = &mut state.editor else {
        return Vec::new();
    };
    let Some((doc, form)) = e.saving.take() else {
        return Vec::new();
    };
    match result {
        Ok(saved) => {
            (e.doc, e.hash, e.original) = (doc, saved.hash, form);
            (e.fail, e.conflict, e.saves) = (None, false, e.saves + 1);
            e.dirty_since = is_dirty(e).then_some(now);
            let more = std::mem::take(&mut e.again) || e.after.is_some();
            state.vault = Some(saved.info);
            carry_on_in_place(state, more)
        }
        Err(reason) => {
            e.conflict = reason.contains(CONFLICT_MARK);
            e.dirty_since = (!e.conflict).then_some(now);
            e.after = None;
            e.fail = Some(reason.clone());
            let text = label_args(
                &state.lang,
                "ui-editor-status-not-saved",
                &[("error", &reason)],
            );
            notice_in_place(state, NoticeKind::Error, text);
            Vec::new()
        }
    }
}
