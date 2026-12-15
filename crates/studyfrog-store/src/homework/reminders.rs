//! Homework reminders already shown, so that each fires once.

use super::codes::corrupt;
use crate::error::{StoreError, sql_err};
use rusqlite::{Connection, params};
use studyfrog_core::uid::Uid;
use studyfrog_md::ulid::{format_ulid, parse_ulid};

/// Every reminder already shown: (item, lead time in minutes).
pub fn fired_homework_reminders(conn: &Connection) -> Result<Vec<(Uid, u32)>, StoreError> {
    let mut stmt = conn
        .prepare("SELECT homework_id, lead_min FROM homework_fired")
        .map_err(sql_err)?;
    let rows = stmt
        .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, u32>(1)?)))
        .map_err(sql_err)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(sql_err)?;
    rows.into_iter()
        .map(|(id, lead)| Ok((parse_ulid(&id).ok_or_else(|| corrupt("ulid", &id))?, lead)))
        .collect()
}

/// Record that a lead-time reminder was shown, so it is not shown again.
pub fn mark_homework_reminder_fired(
    conn: &Connection,
    id: Uid,
    lead_min: u32,
) -> Result<(), StoreError> {
    conn.execute(
        "INSERT OR IGNORE INTO homework_fired (homework_id, lead_min) VALUES (?1, ?2)",
        params![format_ulid(id), lead_min],
    )
    .map_err(sql_err)?;
    Ok(())
}
