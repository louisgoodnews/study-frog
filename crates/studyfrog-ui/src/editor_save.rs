//! Saving the open document by itself (TASK-0200). Pure.
//!
//! An edit is saved when the user finishes a token (typed a whitespace or line break), when something other
//! than text changed, or at the latest [`SAVE_AFTER_MS`] after the first unsaved edit. A pause alone saves
//! nothing. At most one save runs; edits made meanwhile are saved right after it. Leaving the editor, opening
//! another item and exiting save first and then carry on ([`flush_before`]).
use crate::effect::EffectEditor;

use crate::edit_form::apply_form;
use crate::editor::is_dirty;
use crate::effect::Effect;
use crate::msg::Msg;
use crate::state::{Notice, NoticeKind, State};
use studyfrog_service::document::Saved;

/// Unsaved text is saved at the latest this long after the first edit, in milliseconds.
pub const SAVE_AFTER_MS: i64 = 5_000;
/// The start of the service's refusal when the file changed outside StudyFrog.
const CONFLICT_MARK: &str = "was changed outside StudyFrog";

/// True when typing turned `old` into `new` and the last character put in is a whitespace or a line break, so a
/// token (a word) is finished. A deletion never finishes one.
pub fn token_done(old: &str, new: &str) -> bool {
    let (old_len, new_len) = (old.chars().count(), new.chars().count());
    let prefix = old
        .chars()
        .zip(new.chars())
        .take_while(|(a, b)| a == b)
        .count();
    let room = old_len.min(new_len) - prefix;
    let suffix = old
        .chars()
        .rev()
        .zip(new.chars().rev())
        .take(room)
        .take_while(|(a, b)| a == b)
        .count();
    let end = new_len - suffix;
    end > prefix && new.chars().nth(end - 1).is_some_and(char::is_whitespace)
}

/// Sets the notice; there is no effect to ask for.
fn notice_in_place(state: &mut State, kind: NoticeKind, text: impl Into<String>) {
    state.notice = Some(Notice {
        kind,
        text: text.into(),
    });
}

/// Save now, or right after the save that is running.
pub fn save(state: State) -> (State, Vec<Effect>) {
    let mut state = state;
    let fx = save_in_place(&mut state);
    (state, fx)
}

/// Starts a save of the open document if it is unsaved. While a save runs, it asks for another save after it.
fn save_in_place(state: &mut State) -> Vec<Effect> {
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

/// Note that the form changed: start the clock of the first unsaved edit, or stop it when nothing differs.
pub fn edited(state: State, finished: bool) -> (State, Vec<Effect>) {
    let mut state = state;
    let fx = edited_in_place(&mut state, finished);
    (state, fx)
}

/// Starts the unsaved-edit clock, stops it when nothing differs, and saves at once when the edit is finished.
fn edited_in_place(state: &mut State, finished: bool) -> Vec<Effect> {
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
        save_in_place(state)
    } else {
        Vec::new()
    }
}

/// The once-a-second check for the 5 second limit and for the retry of a failed save.
pub fn tick(state: State) -> (State, Vec<Effect>) {
    let mut state = state;
    let fx = tick_in_place(&mut state);
    (state, fx)
}

/// Saves when the unsaved edit is older than `SAVE_AFTER_MS`, no save is running and there is no conflict.
fn tick_in_place(state: &mut State) -> Vec<Effect> {
    let now = state.wall_ms;
    let due = state.editor.as_ref().is_some_and(|e| {
        is_dirty(e)
            && e.saving.is_none()
            && !e.conflict
            && e.dirty_since.is_some_and(|t| now - t >= SAVE_AFTER_MS)
    });
    if due {
        save_in_place(state)
    } else {
        Vec::new()
    }
}

/// The answer of a save.
pub fn saved(state: State, result: Result<Saved, String>) -> (State, Vec<Effect>) {
    let mut state = state;
    let fx = saved_in_place(&mut state, result);
    (state, fx)
}

/// Applies the answer of a save: success adopts the saved document and hash, failure keeps the error and any conflict.
fn saved_in_place(state: &mut State, result: Result<Saved, String>) -> Vec<Effect> {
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
            notice_in_place(state, NoticeKind::Error, format!("Not saved: {reason}"));
            Vec::new()
        }
    }
}

/// After a save: save what was typed meanwhile, or do what was waiting for the file to be safe.
fn carry_on_in_place(state: &mut State, more: bool) -> Vec<Effect> {
    let dirty = state.editor.as_ref().is_some_and(is_dirty);
    if dirty && more {
        return save_in_place(state);
    }
    let waiting = state.editor.as_mut().and_then(|e| e.after.take());
    match (dirty, waiting) {
        (false, Some(then)) => {
            state.replay = Some(then);
        }
        (_, waiting) => {
            if let Some(e) = &mut state.editor {
                e.after = waiting;
            }
        }
    }
    Vec::new()
}

/// Before leaving: when there is something unsaved or a save is running, save and then replay `then`.
/// `None` means there is nothing to wait for and the state is untouched; `Some` is the work to wait for.
pub fn flush_before(state: State, then: Msg) -> (State, Option<Vec<Effect>>) {
    let mut state = state;
    let waiting = flush_before_in_place(&mut state, then);
    (state, waiting)
}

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
        let why = "The file changed outside StudyFrog. Use Reload from disk or Keep mine first.";
        notice_in_place(state, NoticeKind::Error, why);
        return Some(Vec::new());
    }
    if let Some(e) = &mut state.editor {
        e.after = Some(Box::new(then));
    }
    Some(save_in_place(state))
}
