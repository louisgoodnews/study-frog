//! Reading the items a note's inline blocks already produced, and matching each block to its item.

use std::fs;

use studyfrog_core::uid::Uid;
use studyfrog_md::doc::{Doc, doc_meta};
use studyfrog_md::extra::extra_value;
use studyfrog_md::inline_extract::{InlineBlock, extract_key};
use studyfrog_md::parse::parse_doc;

use super::{FROM_FIELD, KEY_FIELD, SyncChange, SyncEntry, answer_with_source};

/// The items of `folder` extracted from the note with the id `from`: (key, uid, path, answer).
pub(super) fn extracted_items(
    session: &crate::session::VaultSession,
    folder: &str,
    from: &str,
) -> Vec<(String, Uid, String, String)> {
    let Ok(dir) = fs::read_dir(session.root.join(folder)) else {
        return Vec::new();
    };
    dir.filter_map(Result::ok)
        .filter(|e| e.path().extension().is_some_and(|x| x == "md"))
        .filter_map(|e| {
            let text = fs::read_to_string(e.path()).ok()?;
            let doc = parse_doc(&text).ok()?;
            let answer = match &doc {
                Doc::Card(c) => c.back.clone(),
                Doc::Question(q) => q.reference.clone(),
                _ => return None,
            };
            (extra_value(&doc, FROM_FIELD)? == from).then_some(())?;
            let key = extra_value(&doc, KEY_FIELD)?;
            let name = e.file_name().to_string_lossy().into_owned();
            Some((key, doc_meta(&doc).uid, format!("{folder}/{name}"), answer))
        })
        .collect()
}

/// The sync entry of one block, matched against the items already extracted (`have`) by its key.
pub(super) fn entry_of(
    block: InlineBlock,
    title: &str,
    have: &[(String, Uid, String, String)],
) -> SyncEntry {
    let answer = answer_with_source(&block, title);
    let key = extract_key(&block);
    let found = have.iter().find(|(k, ..)| *k == key);
    let change = match found {
        None => SyncChange::New,
        Some((.., old)) if old.trim_end() == answer.trim_end() => SyncChange::Unchanged,
        Some(_) => SyncChange::Updated,
    };
    SyncEntry {
        block,
        change,
        existing: found.map(|(_, uid, path, _)| (*uid, path.clone())),
        answer,
    }
}
