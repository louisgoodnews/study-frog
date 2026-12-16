//! Applying one edit to one item: the files it touches are recorded so the change can be undone.

use std::fs;

use studyfrog_core::time::UnixMs;
use studyfrog_core::uid::Uid;
use studyfrog_md::doc::Doc;
use studyfrog_md::render::render_doc;
use studyfrog_store::overview::load_overview;

use crate::create::write_new;
use crate::document::load_document;
use crate::session::{ServiceError, VaultSession};

use super::doc_edit::{edited, stamped};
use super::files::{io, move_to};
use super::types::{BulkEdit, Snapshot};

/// Add the stack `folder` as a reference to the document at `path`, unless it is already in that
/// stack or already referenced there.
fn add_ref(
    session: &VaultSession,
    (doc, path, folder, before): (&Doc, &str, &str, &str),
    now: UnixMs,
    undo: &mut Snapshot,
) -> Result<(), ServiceError> {
    let stacks = load_overview(&session.conn)
        .map_err(ServiceError::Store)?
        .stacks;
    let Some(st) = stacks.iter().find(|s| s.folder == folder) else {
        return Err(ServiceError::Invalid(format!(
            "there is no stack \"{folder}\""
        )));
    };
    if path.starts_with(&format!("{folder}/")) {
        return Ok(());
    }
    let id = studyfrog_md::ulid::format_ulid(st.uid);
    let mut refs = studyfrog_md::refs::references_of(doc);
    if refs.contains(&id) {
        return Ok(());
    }
    refs.push(id);
    let doc = studyfrog_md::refs::with_references(doc, &refs);
    let text = render_doc(&stamped(&doc, now)).map_err(|e| ServiceError::Invalid(e.to_string()))?;
    undo.0.push((path.to_owned(), Some(before.to_owned())));
    write_new(&session.root.join(path), &text)
}

/// Apply one edit to one item; the files it touched go to `undo`.
pub(super) fn one(
    session: &VaultSession,
    (uid, edit, now): (Uid, &BulkEdit, UnixMs),
    undo: &mut Snapshot,
) -> Result<(), ServiceError> {
    let loaded = load_document(session, uid)?;
    if matches!(loaded.doc, Doc::Stack(_)) {
        return Err(ServiceError::Invalid(
            "a stack is not changed here".to_owned(),
        ));
    }
    let path = loaded.path.as_str();
    let before = fs::read_to_string(session.root.join(path)).map_err(|e| io(path, &e))?;
    match edit {
        BulkEdit::Delete => {
            undo.0.push((path.to_owned(), Some(before)));
            fs::remove_file(session.root.join(path)).map_err(|e| io(path, &e))
        }
        BulkEdit::MoveTo(folder) => {
            let target = move_to(session, path, folder)?;
            undo.0.push((path.to_owned(), Some(before)));
            undo.0.push((target, None));
            Ok(())
        }
        BulkEdit::AddTo(folder) => {
            add_ref(session, (&loaded.doc, path, folder, &before), now, undo)
        }
        field => {
            let doc = edited(&loaded.doc, field).map(|d| stamped(&d, now));
            let text = doc
                .map_or_else(|| Ok(before.clone()), |d| render_doc(&d))
                .map_err(|e| ServiceError::Invalid(e.to_string()))?;
            undo.0.push((path.to_owned(), Some(before)));
            write_new(&session.root.join(path), &text)
        }
    }
}
