//! Diary entries linked to one item, stack or run.

use super::lists::query_entries;
use crate::diary::StoredDiaryEntry;
use crate::error::StoreError;
use rusqlite::Connection;
use studyfrog_core::uid::Uid;
use studyfrog_md::ulid::format_ulid;

/// Find all diary entries linked to an item.
pub fn diary_entries_for_item(
    conn: &Connection,
    item_uid: Uid,
) -> Result<Vec<StoredDiaryEntry>, StoreError> {
    let uid_str = format_ulid(item_uid);
    query_entries(
        conn,
        "SELECT d.uid, d.path, d.date, d.title, d.study_minutes, d.ratings_json, d.content, d.mtime
         FROM diary_entries d
         JOIN diary_items i ON i.diary_uid = d.uid
         WHERE i.item_uid = ?1
         ORDER BY d.date DESC, d.path",
        &[&uid_str],
    )
}

/// Find all diary entries linked to a stack reference.
pub fn diary_entries_for_stack(
    conn: &Connection,
    stack_ref: &str,
) -> Result<Vec<StoredDiaryEntry>, StoreError> {
    query_entries(
        conn,
        "SELECT d.uid, d.path, d.date, d.title, d.study_minutes, d.ratings_json, d.content, d.mtime
         FROM diary_entries d
         JOIN diary_stacks s ON s.diary_uid = d.uid
         WHERE s.stack_ref = ?1
         ORDER BY d.date DESC, d.path",
        &[&stack_ref],
    )
}

/// Find all diary entries linked to a rehearsal run.
pub fn diary_entries_for_run(
    conn: &Connection,
    run_uid: Uid,
) -> Result<Vec<StoredDiaryEntry>, StoreError> {
    let uid_str = format_ulid(run_uid);
    query_entries(
        conn,
        "SELECT d.uid, d.path, d.date, d.title, d.study_minutes, d.ratings_json, d.content, d.mtime
         FROM diary_entries d
         JOIN diary_runs r ON r.diary_uid = d.uid
         WHERE r.run_uid = ?1
         ORDER BY d.date DESC, d.path",
        &[&uid_str],
    )
}
