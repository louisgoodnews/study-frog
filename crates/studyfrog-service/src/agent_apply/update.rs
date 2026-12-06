//! Changing the fields of an existing item in answer to an accepted proposal.

use studyfrog_core::time::UnixMs;
use studyfrog_md::doc::Doc;
use studyfrog_md::ulid::parse_ulid;

use crate::document::{load_document, save_document};
use crate::session::{ServiceError, VaultSession};

/// Set the named text field of `doc`; `false` when this kind of item has no such field.
fn set_field(doc: &mut Doc, field: &str, text: &str) -> bool {
    match (doc, field) {
        (Doc::Note(d), "body") => d.body = text.to_owned(),
        (Doc::Card(d), "front") => d.front = text.to_owned(),
        (Doc::Card(d), "back") => d.back = text.to_owned(),
        (Doc::Question(d), "prompt") => d.prompt = text.to_owned(),
        (Doc::Question(d), "reference") => d.reference = text.to_owned(),
        (Doc::Stack(d), "body") => d.body = text.to_owned(),
        (Doc::Diary(d), "body") => d.body = text.to_owned(),
        _ => return false,
    }
    true
}

/// Set each `(field, text)` of the item `uid` and save it; an unknown field for the item's kind is an error.
pub(super) fn update(
    session: &mut VaultSession,
    uid: &str,
    fields: &[(String, String)],
    now: UnixMs,
) -> Result<(), ServiceError> {
    let id =
        parse_ulid(uid).ok_or_else(|| ServiceError::Invalid(format!("{uid} is not an item id")))?;
    let loaded = load_document(session, id)?;
    let mut doc = loaded.doc.clone();
    for (field, text) in fields {
        if !set_field(&mut doc, field, text) {
            return Err(ServiceError::Invalid(format!(
                "an item of this kind has no \"{field}\""
            )));
        }
    }
    save_document(session, &loaded.path, &doc, loaded.hash, now).map(|_| ())
}
