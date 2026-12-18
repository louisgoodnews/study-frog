//! Tags of the indexed items, keyed by item id (read in bulk for queue building).

use rusqlite::Connection;

use crate::error::{StoreError, sql_err};

/// The tags of each item in the database, grouped by item id.
pub(crate) fn tags_by_item(
    conn: &Connection,
) -> Result<std::collections::HashMap<String, Vec<String>>, StoreError> {
    let mut stmt = conn
        .prepare("SELECT uid, tag FROM tag ORDER BY uid, tag")
        .map_err(sql_err)?;
    let rows = stmt
        .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))
        .map_err(sql_err)?;
    let mut map: std::collections::HashMap<String, Vec<String>> = std::collections::HashMap::new();
    for row in rows {
        let (uid, tag) = row.map_err(sql_err)?;
        map.entry(uid).or_default().push(tag);
    }
    Ok(map)
}
