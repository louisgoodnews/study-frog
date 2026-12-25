//! Edits to the open document and the lookup of what links to it. Pure.

use studyfrog_core::item_color::normalize_color;
use studyfrog_core::uid::Uid;
use studyfrog_md::blocks::parse_blocks;

use crate::editor::notice;
use crate::editor_save::token::token_done;
use crate::effect::Effect;
use crate::model::ui_language::label_args;
use crate::msg::EditAction;
use crate::state::{NoticeKind, State};

/// Keep the curve of the open item.
pub(crate) fn curve(
    state: &mut State,
    uid: Uid,
    curve: Box<studyfrog_service::fam_curve::ItemCurve>,
) {
    if let Some(e) = state.editor.as_mut().filter(|e| e.uid == uid) {
        e.curve = Some(curve);
    }
}

/// Reports a read or link lookup error as a notice.
fn err_notice(state: &mut State, key: &str, why: &str) {
    let text = label_args(&state.lang, key, &[("error", why)]);
    notice(state, NoticeKind::Error, text);
}

/// Keep the format-fit rows of the open item (STORY-0329), or say why they could not be read.
pub(crate) fn format_fit(
    state: &mut State,
    uid: Uid,
    result: Result<Vec<(String, String)>, String>,
) {
    match result {
        Ok(rows) => {
            if let Some(e) = state.editor.as_mut().filter(|e| e.uid == uid) {
                e.fit_lines = rows;
            }
        }
        Err(why) => err_notice(state, "ui-editor-format-fit-failed", &why),
    }
}

/// Keep the links to the open item, or say why they could not be found.
pub(crate) fn backlinks(
    state: &mut State,
    uid: Uid,
    result: Result<Vec<studyfrog_store::overview::ItemRow>, String>,
) -> Vec<Effect> {
    match result {
        Ok(rows) => {
            if let Some(e) = state.editor.as_mut().filter(|e| e.uid == uid) {
                e.backlinks = rows;
            }
        }
        Err(why) => err_notice(state, "ui-editor-backlinks-failed", &why),
    }
    Vec::new()
}

/// Applies one edit of the open document, then saves it when the edit is finished.
pub(crate) fn edit(state: &mut State, action: EditAction) -> Vec<Effect> {
    let mut finished = true;
    if let Some(e) = &mut state.editor {
        match action {
            EditAction::Title(t) => {
                finished = token_done(&e.form.title, &t);
                e.form.title = t;
            }
            EditAction::Tags(t) => {
                finished = token_done(&e.form.tags, &t);
                e.form.tags = t;
            }
            EditAction::Priority(p) => e.form.priority = p,
            EditAction::Difficulty(d) => e.form.difficulty = d,
            EditAction::Status(s) => e.form.status = s,
            EditAction::AnswerType(t) => e.form.answer_type = t,
            EditAction::Color(c) => e.form.color = c.and_then(|c| normalize_color(&c)),
            EditAction::Occlusion(o) => e.form.occlusion = o,
            EditAction::AddComment(c) => e.form.comments.push(c),
            EditAction::DeleteComment(id) => e.form.comments.retain(|c| c.id != id),
            EditAction::Subject(name, on) => {
                e.form.subjects.retain(|s| *s != name);
                if on {
                    e.form.subjects.push(name);
                }
            }
            EditAction::AddReference(id) => {
                if !e.form.referenced_by.contains(&id) {
                    e.form.referenced_by.push(id);
                }
            }
            EditAction::RemoveReference(id) => {
                e.form.referenced_by.retain(|x| x != &id);
            }
            EditAction::AskDelete(on) => {
                state.modal =
                    on.then(|| crate::modal_types::Modal::DeleteItem(e.uid, e.form.title.clone()));
                return Vec::new();
            }
            EditAction::ConfirmDelete => {
                let uid = e.uid;
                state.editor = None;
                state.screen = crate::state::Screen::Library;
                let effect = Effect::Library(crate::library_bulk::LibraryEffect::Bulk(
                    vec![uid],
                    studyfrog_service::bulk::BulkEdit::Delete,
                ));
                return vec![effect];
            }
            EditAction::Field(i, text) => {
                if let Some(f) = e.form.fields.get_mut(i) {
                    finished = token_done(&f.text, &text);
                    f.text = text;
                    e.previews[i] = parse_blocks(&f.text);
                }
            }
        }
    }
    crate::editor_save::edited(state, finished)
}

/// Replaces `old_rel` with `new_rel` in any matching field of the open item, rebuilds previews, and saves.
pub(crate) fn replace_picture_path(state: &mut State, old_rel: &str, new_rel: &str) -> Vec<Effect> {
    let mut changed = false;
    if let Some(e) = &mut state.editor {
        for (i, f) in e.form.fields.iter_mut().enumerate() {
            if f.text.contains(old_rel) {
                f.text = f.text.replace(old_rel, new_rel);
                if let Some(preview) = e.previews.get_mut(i) {
                    *preview = parse_blocks(&f.text);
                }
                changed = true;
            }
        }
    }
    if changed {
        crate::editor_save::edited(state, true)
    } else {
        Vec::new()
    }
}
