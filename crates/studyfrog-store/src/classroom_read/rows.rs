//! Helpers shared by the classroom reads: run a query into a list, and check a stored index.

use crate::error::{StoreError, sql_err};
use crate::runs::corrupt;
use rusqlite::{Connection, Params, Row};

/// Runs a query and collects the rows, mapping each with `map`.
pub(crate) fn query_all<P: Params, T>(
    conn: &Connection,
    sql: &str,
    p: P,
    map: impl FnMut(&Row<'_>) -> rusqlite::Result<T>,
) -> Result<Vec<T>, StoreError> {
    let mut stmt = conn.prepare(sql).map_err(sql_err)?;
    let rows = stmt.query_map(p, map).map_err(sql_err)?;
    rows.map(|r| r.map_err(sql_err)).collect()
}

/// A stored index, which must not be negative.
pub(crate) fn index_of(value: i64) -> Result<usize, StoreError> {
    usize::try_from(value).map_err(|_| corrupt("index", &value.to_string()))
}
