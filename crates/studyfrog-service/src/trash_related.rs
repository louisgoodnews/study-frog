//! Which items go to the trash with a question. Decision DEC-0088: the items the question links to by
//! wikilink, and that no other live item links to, so that they are not orphaned from their other uses.

use rusqlite::{Connection, params};
use studyfrog_store::error::StoreError;

use crate::session::ServiceError;

/// Vault-relative paths of the items related to the question at `question_path`, sorted and unique.
/// Stacks and the question itself are never related.
pub fn related_paths(conn: &Connection, question_path: &str) -> Result<Vec<String>, ServiceError> {
    let sql = "SELECT DISTINCT i.path FROM link l
        JOIN item q ON q.uid = l.src_uid
        JOIN item i ON i.title = l.target COLLATE NOCASE
        WHERE q.path = ?1 AND q.kind = 'question'
          AND i.kind != 'stack' AND i.path != ?1
          AND NOT EXISTS (
            SELECT 1 FROM link l2 JOIN item o ON o.uid = l2.src_uid
            WHERE l2.target = l.target COLLATE NOCASE
              AND o.kind != 'stack' AND o.path != ?1
          )
        ORDER BY i.path";
    let mut stmt = conn.prepare(sql).map_err(sql_err)?;
    let rows = stmt
        .query_map(params![question_path], |r| r.get::<_, String>(0))
        .map_err(sql_err)?;
    rows.map(|r| r.map_err(sql_err)).collect()
}

/// Wraps a database error as a service error.
fn sql_err(e: rusqlite::Error) -> ServiceError {
    ServiceError::Store(StoreError::Sql(e.to_string()))
}
