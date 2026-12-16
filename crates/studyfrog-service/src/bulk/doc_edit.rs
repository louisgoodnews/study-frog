//! Field edits to a document: the document with one field changed, and stamped as updated.

use studyfrog_core::event::difficulty_name;
use studyfrog_core::priority::priority_name;
use studyfrog_core::time::UnixMs;
use studyfrog_md::doc::Doc;
use studyfrog_md::extra::with_extra;
use studyfrog_md::status::with_status;

use super::types::BulkEdit;

/// The tags of a document, whichever kind of document it is.
fn tags_of(doc: &mut Doc) -> &mut Vec<String> {
    match doc {
        Doc::Stack(d) => &mut d.meta.tags,
        Doc::Note(d) => &mut d.meta.tags,
        Doc::Card(d) => &mut d.meta.tags,
        Doc::Question(d) => &mut d.meta.tags,
        Doc::Diary(d) => &mut d.meta.tags,
    }
}

/// The document with its `updated` time set to `now`.
pub(super) fn stamped(doc: &Doc, now: UnixMs) -> Doc {
    let mut doc = doc.clone();
    match &mut doc {
        Doc::Stack(d) => d.meta.updated = Some(now),
        Doc::Note(d) => d.meta.updated = Some(now),
        Doc::Card(d) => d.meta.updated = Some(now),
        Doc::Question(d) => d.meta.updated = Some(now),
        Doc::Diary(d) => d.meta.updated = Some(now),
    }
    doc
}

/// The document with a field edit applied; `None` for the edits that are not field edits.
pub(super) fn edited(doc: &Doc, edit: &BulkEdit) -> Option<Doc> {
    let mut out = match edit {
        BulkEdit::Status(s) => with_status(doc, Some(*s)),
        BulkEdit::Priority(p) => with_extra(doc, "priority", Some(priority_name(*p))),
        BulkEdit::Difficulty(d) => with_extra(doc, "difficulty", Some(difficulty_name(*d))),
        BulkEdit::AddTag(_) | BulkEdit::RemoveTag(_) => doc.clone(),
        BulkEdit::MoveTo(_) | BulkEdit::AddTo(_) | BulkEdit::Delete => return None,
    };
    match edit {
        BulkEdit::AddTag(t) if !tags_of(&mut out).contains(t) => tags_of(&mut out).push(t.clone()),
        BulkEdit::RemoveTag(t) => tags_of(&mut out).retain(|x| x != t),
        _ => {}
    }
    Some(out)
}
