//! Queries for the home screen: items due, recently changed, and counts by status.

use super::rows::ItemRow;
use crate::error::{StoreError, sql_err};
use crate::item_rows::{ITEM_COLS, item_row, raw_item};
use rusqlite::Connection;

/// The items due at `now_ms` or earlier, the most overdue first, at most `limit`.
pub fn due_items(conn: &Connection, now_ms: i64, limit: usize) -> Result<Vec<ItemRow>, StoreError> {
    let sql = format!(
        "SELECT {ITEM_COLS}
               FROM item i LEFT JOIN mem_primary m ON m.item_uid = i.uid LEFT JOIN sm2_primary s ON s.item_uid = i.uid
               WHERE i.kind != 'stack' AND COALESCE(m.due_ms, s.due_ms) <= ?1 ORDER BY due, i.path LIMIT ?2"
    );
    let mut stmt = conn.prepare(&sql).map_err(sql_err)?;
    let rows = stmt
        .query_map((now_ms, limit as i64), raw_item)
        .map_err(sql_err)?;
    rows.map(|r| item_row(r.map_err(sql_err)?)).collect()
}

/// The items edited most recently (by the time in their front matter, else when they were created),
/// newest first.
pub fn recent_items(conn: &Connection, limit: usize) -> Result<Vec<ItemRow>, StoreError> {
    let sql = format!(
        "SELECT {ITEM_COLS}
               FROM item i LEFT JOIN mem_primary m ON m.item_uid = i.uid LEFT JOIN sm2_primary s ON s.item_uid = i.uid
               WHERE i.kind != 'stack' ORDER BY COALESCE(i.updated_ms, i.created_ms, 0) DESC, i.path LIMIT ?1"
    );
    let mut stmt = conn.prepare(&sql).map_err(sql_err)?;
    let rows = stmt.query_map([limit as i64], raw_item).map_err(sql_err)?;
    rows.map(|r| item_row(r.map_err(sql_err)?)).collect()
}

/// How many items of the stack in `folder` and of every stack below it are in each status, in menu order.
/// The status is the stored one, else `learning` for an item with a review and `new` for one without
/// (the same rule as [`studyfrog_core::status::effective_status`]).
pub fn status_counts(
    conn: &Connection,
    folder: &str,
) -> Result<Vec<(studyfrog_core::status::Status, u32)>, StoreError> {
    let escaped = folder
        .replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_");
    let sql = "SELECT COALESCE(i.status, CASE WHEN EXISTS(SELECT 1 FROM review_once r WHERE r.item_uid = i.uid)
                    THEN 'learning' ELSE 'new' END), COUNT(*)
               FROM item i
               WHERE i.kind != 'stack' AND (i.stack_path = ?1 OR i.stack_path LIKE ?2 ESCAPE '\\')
               GROUP BY 1";
    let mut stmt = conn.prepare(sql).map_err(sql_err)?;
    let rows = stmt
        .query_map((folder, format!("{escaped}/%")), |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, u32>(1)?))
        })
        .map_err(sql_err)?;
    let found: Vec<(String, u32)> = rows.collect::<Result<_, _>>().map_err(sql_err)?;
    let count_of = |word: &str| found.iter().find(|(w, _)| w == word).map_or(0, |(_, n)| *n);
    Ok(studyfrog_core::status::STATUSES
        .into_iter()
        .map(|s| (s, count_of(studyfrog_core::status::status_name(s))))
        .collect())
}
