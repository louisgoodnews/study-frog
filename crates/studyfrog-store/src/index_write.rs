//! Writing the outcome of one scanned file into the derived index.

use rusqlite::{Transaction, params};
use studyfrog_md::doc::{Doc, doc_meta};
use studyfrog_md::error::describe_parse_error;
use studyfrog_md::ulid::format_ulid;

use crate::error::{StoreError, sql_err};
use crate::index::run;
use crate::scan::ScannedFile;

/// The upsert that records a file's stat data, hash, uid or error.
const UPSERT_FILE: &str = "INSERT INTO file (path, size, mtime_ns, hash, uid, error)
    VALUES (?1, ?2, ?3, ?4, ?5, ?6)
    ON CONFLICT(path) DO UPDATE SET size = ?2, mtime_ns = ?3, hash = ?4, uid = ?5, error = ?6";

/// Whether the schema has the diary tables (user version 23 or later).
fn has_diary(tx: &Transaction) -> bool {
    tx.pragma_query_value(None, "user_version", |row| row.get::<_, u32>(0))
        .is_ok_and(|v| v >= 23)
}

/// Write the outcome of reading one file: an item with links and tags, or an error entry.
pub fn write_scanned(tx: &Transaction, f: &ScannedFile) -> Result<(), StoreError> {
    let (uid, error) = match &f.outcome {
        Ok(doc) => (Some(format_ulid(doc_meta(doc).uid)), None),
        Err(e) => (None, Some(describe_parse_error(e))),
    };
    let file = &f.file;
    tx.prepare_cached(UPSERT_FILE)
        .and_then(|mut s| {
            s.execute(params![
                file.rel,
                file.size as i64,
                file.mtime_ns,
                f.hash as i64,
                uid,
                error
            ])
        })
        .map_err(sql_err)?;
    run(tx, "DELETE FROM item WHERE path = ?1", [&file.rel])?;
    run(
        tx,
        "DELETE FROM stack_identity WHERE path = ?1",
        [&file.rel],
    )?;
    if has_diary(tx) {
        run(tx, "DELETE FROM diary_entries WHERE path = ?1", [&file.rel])?;
    }
    match &f.outcome {
        Ok(Doc::Diary(diary)) if has_diary(tx) => {
            crate::diary::write_diary_entry(tx, &file.rel, file.mtime_ns, diary)
        }
        Ok(Doc::Diary(_)) => Ok(()),
        Ok(doc) => crate::index_item::write_item(tx, &file.rel, f.stack.as_deref(), doc),
        Err(_) => Ok(()),
    }
}
