//! Item rows for the library lists and for search.

use crate::error::{StoreError, sql_err};
use crate::item_rows::{ITEM_COLS, item_row, raw_item};
use rusqlite::Connection;
use studyfrog_core::uid::Uid;

/// One item of a stack (or of the inbox) as the UI lists it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemRow {
    /// Item identity.
    pub uid: Uid,
    /// Title.
    pub title: String,
    /// Note, card or question.
    pub kind: studyfrog_core::plan::ItemKind,
    /// Vault-relative path of the file.
    pub path: String,
    /// When the item is next due; `None` for items that were never reviewed.
    pub due: Option<studyfrog_core::time::UnixMs>,
    /// Its status: the stored one, else derived from whether it was ever reviewed.
    pub status: studyfrog_core::status::Status,
}

/// Items directly in `folder` (`None` for the inbox), without the stack file, ordered by path.
pub fn list_items(conn: &Connection, folder: Option<&str>) -> Result<Vec<ItemRow>, StoreError> {
    let sql = format!(
        "SELECT {ITEM_COLS}
               FROM item i LEFT JOIN mem_primary m ON m.item_uid = i.uid LEFT JOIN sm2_primary s ON s.item_uid = i.uid
               WHERE i.stack_path IS ?1 AND i.kind != 'stack' ORDER BY i.path"
    );
    let mut stmt = conn.prepare(&sql).map_err(sql_err)?;
    let rows = stmt.query_map([folder], raw_item).map_err(sql_err)?;
    rows.map(|r| item_row(r.map_err(sql_err)?)).collect()
}

/// Items whose title contains `query` (case-insensitive; `%` and `_` taken literally) or whose key it is
/// (`flashcard_7`); that item first, then titles starting with it; at most `limit`, none for an empty query.
pub fn search_items(
    conn: &Connection,
    query: &str,
    limit: usize,
) -> Result<Vec<ItemRow>, StoreError> {
    let needle = query.trim();
    if needle.is_empty() {
        return Ok(Vec::new());
    }
    let escaped = needle
        .replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_");
    let sql = format!(
        "SELECT {ITEM_COLS}
               FROM item i LEFT JOIN mem_primary m ON m.item_uid = i.uid LEFT JOIN sm2_primary s ON s.item_uid = i.uid
               WHERE i.kind != 'stack' AND (i.title LIKE ?1 ESCAPE '\\' OR i.key = ?4)
               ORDER BY (i.key IS ?4) DESC, (i.title LIKE ?2 ESCAPE '\\') DESC, i.title COLLATE NOCASE, i.path LIMIT ?3"
    );
    let mut stmt = conn.prepare(&sql).map_err(sql_err)?;
    let key = studyfrog_core::item_key::normalize_key(needle);
    let (contains, starts) = (format!("%{escaped}%"), format!("{escaped}%"));
    let params = (contains, starts, limit as i64, key);
    let rows = stmt.query_map(params, raw_item).map_err(sql_err)?;
    rows.map(|r| item_row(r.map_err(sql_err)?)).collect()
}
