//! Per-stack activity within a day window, counted from the review history.

use std::collections::HashMap;

use rusqlite::{Connection, params};
use studyfrog_core::time::UnixMs;
use studyfrog_core::uid::Uid;

use crate::error::{StoreError, sql_err};
use crate::settings::uid_of;

/// What a stack has already done within a day window.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DailyCounts {
    /// Distinct items whose very first review happened in the window.
    pub new_done: u32,
    /// Distinct items reviewed in the window that had been reviewed before it.
    pub reviews_done: u32,
}

/// The query behind [`daily_counts`]: first review per item and stack, then the window's reviews.
const COUNTS_SQL: &str = "
WITH first AS (SELECT item_uid, stack_uid, MIN(at_ms) AS first_at FROM review GROUP BY item_uid, stack_uid)
SELECT s.uid,
       COUNT(DISTINCT CASE WHEN f.first_at >= ?1 THEN r.item_uid END),
       COUNT(DISTINCT CASE WHEN f.first_at < ?1 THEN r.item_uid END)
FROM review r
JOIN first f ON f.item_uid = r.item_uid AND f.stack_uid = r.stack_uid
JOIN stack_setting s ON s.uid = r.stack_uid
WHERE r.at_ms >= ?1 AND r.at_ms < ?2
GROUP BY s.uid";

/// Per-stack activity within `[start, end)`, from the review history. Practice-only runs write no
/// reviews and so never count.
pub fn daily_counts(
    conn: &Connection,
    start: UnixMs,
    end: UnixMs,
) -> Result<HashMap<Uid, DailyCounts>, StoreError> {
    let mut stmt = conn.prepare(COUNTS_SQL).map_err(sql_err)?;
    let rows = stmt
        .query_map(params![start.0, end.0], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, u32>(1)?,
                r.get::<_, u32>(2)?,
            ))
        })
        .map_err(sql_err)?;
    let mut counts = HashMap::new();
    for row in rows {
        let (stack, new_done, reviews_done) = row.map_err(sql_err)?;
        counts.insert(
            uid_of(&stack)?,
            DailyCounts {
                new_done,
                reviews_done,
            },
        );
    }
    Ok(counts)
}
