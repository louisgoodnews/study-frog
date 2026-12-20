//! Loading an item for the rehearsal screen: its file, and the view of it that the screen shows.

use std::fs;

use studyfrog_core::uid::Uid;
use studyfrog_md::doc::Doc;
use studyfrog_md::parse::parse_doc;
use studyfrog_store::overview::item_path;
use studyfrog_store::schedule::load_reviews;

use crate::session::{ServiceError, VaultSession};

use super::shape::content_of;
use super::types::ItemContent;

/// Read and parse the item's file. The path comes from the index, so a renamed file is found.
pub fn load_doc(session: &VaultSession, uid: Uid) -> Result<Doc, ServiceError> {
    let rel = item_path(&session.conn, uid)
        .map_err(ServiceError::Store)?
        .ok_or_else(|| ServiceError::Invalid("that item is no longer in the vault".to_owned()))?;
    let path = session.root.join(&rel);
    let text = fs::read_to_string(&path).map_err(|e| ServiceError::Io(format!("{rel}: {e}")))?;
    parse_doc(&text).map_err(|e| ServiceError::Invalid(format!("{rel}: {e}")))
}

/// What the rehearsal screen shows for an item.
pub fn load_item_content(session: &VaultSession, uid: Uid) -> Result<ItemContent, ServiceError> {
    let reviews = load_reviews(&session.conn, uid).map_err(ServiceError::Store)?;
    let previous = reviews.last().map(|r| r.rating);
    load_doc(session, uid).map(|doc| {
        let content = ItemContent {
            previous,
            source: studyfrog_md::extra::extra_value(&doc, "source"),
            answer_type: studyfrog_md::extra::extra_value(&doc, "answer_type"),
            language: studyfrog_md::extra::extra_value(&doc, "language"),
            hint: studyfrog_md::hint::hint_of(&doc),
            color: studyfrog_md::extra::extra_value(&doc, studyfrog_core::item_color::COLOR_FIELD)
                .and_then(|c| studyfrog_core::item_color::normalize_color(&c)),
            ..content_of(&doc)
        };
        let content = crate::content_case::with_case(&doc, content);
        let content = crate::content_cloze::with_cloze(&doc, content, reviews.len());
        crate::content_occlusion::with_occlusion_view(&doc, content, reviews.len())
    })
}
