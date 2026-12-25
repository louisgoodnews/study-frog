//! Performing the document effects that rehearsal asks for: reading, saving and commenting on an item in a run.

use studyfrog_core::time::UnixMs;
use studyfrog_core::uid::Uid;
use studyfrog_md::doc::Doc;
use studyfrog_service::document::{load_document, save_document};

use crate::exec::Worker;
use crate::msg::Msg;

/// Read a document for editing during rehearsal.
pub fn load_rehearsal_doc_msg(w: &Worker, uid: Uid) -> Msg {
    let res = match &w.session {
        Some(s) => load_document(s, uid).map_err(|e| e.to_string()),
        None => Err(crate::view::help::tr("ui-exec-no-vault")),
    };
    Msg::RehearsalEdit(crate::rehearsal_edit::RehearsalEditMsg::Loaded(
        uid,
        Box::new(res),
    ))
}

/// Write an edited document from rehearsal.
pub fn save_rehearsal_doc_msg(
    w: &mut Worker,
    uid: Uid,
    path: &str,
    doc: &Doc,
    hash: u64,
    now_ns: i64,
) -> Msg {
    let res = match &mut w.session {
        Some(s) => save_document(s, path, doc, hash, UnixMs(now_ns / 1_000_000))
            .map(|_| uid)
            .map_err(|e| e.to_string()),
        None => Err(crate::view::help::tr("ui-exec-no-vault")),
    };
    Msg::RehearsalEdit(crate::rehearsal_edit::RehearsalEditMsg::Saved(res))
}

/// Append a comment to an item during rehearsal.
pub fn append_rehearsal_comment_msg(
    w: &mut Worker,
    uid: Uid,
    comment: studyfrog_core::comment::ItemComment,
    now_ns: i64,
) -> Msg {
    let res = match &mut w.session {
        Some(s) => {
            studyfrog_service::document::append_comment(s, uid, comment, UnixMs(now_ns / 1_000_000))
                .map(|_| uid)
                .map_err(|e| e.to_string())
        }
        None => Err(crate::view::help::tr("ui-exec-no-vault")),
    };
    Msg::RehearsalEdit(crate::rehearsal_edit::RehearsalEditMsg::Saved(res))
}
