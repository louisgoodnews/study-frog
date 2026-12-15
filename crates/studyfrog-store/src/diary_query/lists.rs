//! Diary queries by day, by text and by id, and every entry.

use super::rows::load_entry_links;
use super::rows::row_to_entry;
use crate::diary::StoredDiaryEntry;
use crate::error::{StoreError, sql_err};
use rusqlite::Connection;
use studyfrog_core::civil::{Date, format_date};
use studyfrog_core::uid::Uid;
use studyfrog_md::ulid::format_ulid;

/// Run a diary query, and attach the links of every entry it returns.
pub(super) fn query_entries(
    conn: &Connection,
    sql: &str,
    params: &[&dyn rusqlite::ToSql],
) -> Result<Vec<StoredDiaryEntry>, StoreError> {
    let mut stmt = conn.prepare_cached(sql).map_err(sql_err)?;
    let base_entries: Vec<StoredDiaryEntry> = stmt
        .query_map(params, row_to_entry)
        .map_err(sql_err)?
        .filter_map(Result::ok)
        .collect();

    let mut entries = Vec::with_capacity(base_entries.len());
    for mut entry in base_entries {
        load_entry_links(conn, &mut entry)?;
        entries.push(entry);
    }
    Ok(entries)
}

/// List all diary entries for a given civil date.
pub fn list_diary_entries_by_day(
    conn: &Connection,
    date: Date,
) -> Result<Vec<StoredDiaryEntry>, StoreError> {
    let date_str = format_date(date);
    query_entries(
        conn,
        "SELECT uid, path, date, title, study_minutes, ratings_json, content, mtime
         FROM diary_entries WHERE date = ?1 ORDER BY path",
        &[&date_str],
    )
}

/// Search diary entries by text matching title or content.
pub fn search_diary_entries(
    conn: &Connection,
    query: &str,
) -> Result<Vec<StoredDiaryEntry>, StoreError> {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return Ok(Vec::new());
    }
    let pattern = format!("%{trimmed}%");
    query_entries(
        conn,
        "SELECT uid, path, date, title, study_minutes, ratings_json, content, mtime
         FROM diary_entries
         WHERE title LIKE ?1 OR content LIKE ?1
         ORDER BY date DESC, path",
        &[&pattern],
    )
}

/// Load a specific diary entry by its UID.
pub fn load_diary_entry(
    conn: &Connection,
    uid: Uid,
) -> Result<Option<StoredDiaryEntry>, StoreError> {
    let uid_str = format_ulid(uid);
    let mut entries = query_entries(
        conn,
        "SELECT uid, path, date, title, study_minutes, ratings_json, content, mtime
         FROM diary_entries WHERE uid = ?1",
        &[&uid_str],
    )?;
    Ok(entries.pop())
}

/// List all diary entries ordered chronologically.
pub fn list_all_diary_entries(conn: &Connection) -> Result<Vec<StoredDiaryEntry>, StoreError> {
    query_entries(
        conn,
        "SELECT uid, path, date, title, study_minutes, ratings_json, content, mtime
         FROM diary_entries ORDER BY date DESC, path",
        &[],
    )
}
