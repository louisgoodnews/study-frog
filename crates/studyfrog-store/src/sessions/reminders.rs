//! Reminders already shown, so that each occurrence fires once.

use super::codec::corrupt;
use crate::error::{StoreError, sql_err};
use rusqlite::{Connection, params};
use studyfrog_core::civil::{format_date, parse_date};
use studyfrog_core::uid::Uid;
use studyfrog_md::ulid::{format_ulid, parse_ulid};

/// Remember that this reminder was shown for this occurrence.
pub fn mark_reminder_fired(
    conn: &Connection,
    id: Uid,
    date: studyfrog_core::civil::Date,
    minutes_before: u32,
) -> Result<(), StoreError> {
    let sql = "INSERT OR IGNORE INTO reminder_fired (session_id, date, minutes_before) VALUES (?1, ?2, ?3)";
    conn.execute(
        sql,
        params![format_ulid(id), format_date(date), minutes_before],
    )
    .map(|_| ())
    .map_err(sql_err)
}

/// Every reminder shown for occurrences on or after `since`.
pub fn fired_reminders(
    conn: &Connection,
    since: studyfrog_core::civil::Date,
) -> Result<Vec<(Uid, studyfrog_core::civil::Date, u32)>, StoreError> {
    let sql = "SELECT session_id, date, minutes_before FROM reminder_fired WHERE date >= ?1";
    let mut stmt = conn.prepare(sql).map_err(sql_err)?;
    let rows = stmt
        .query_map([format_date(since)], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, u32>(2)?,
            ))
        })
        .map_err(sql_err)?;
    rows.map(|row| {
        let (id, d, m) = row.map_err(sql_err)?;
        Ok((
            parse_ulid(&id).ok_or_else(|| corrupt("ulid", &id))?,
            parse_date(&d).ok_or_else(|| corrupt("date", &d))?,
            m,
        ))
    })
    .collect()
}
