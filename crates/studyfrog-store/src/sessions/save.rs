//! Writing a calendar session and deleting one.

use super::codec::ends_columns;
use super::codec::repeat_columns;
use crate::error::{StoreError, sql_err};
use rusqlite::{Connection, params};
use studyfrog_calendar::session::{Session, event_kind_name};
use studyfrog_core::civil::format_date;
use studyfrog_core::uid::Uid;
use studyfrog_md::ulid::format_ulid;

/// Insert or replace a session (and its cancelled dates) in one transaction.
pub fn save_session(conn: &mut Connection, s: &Session) -> Result<(), StoreError> {
    let tx = conn.transaction().map_err(sql_err)?;
    let (kind, every, days) = repeat_columns(s.repeat);
    let (ends, ends_date, ends_count) = ends_columns(s.ends);
    let id = format_ulid(s.id);
    tx.execute(
        "INSERT INTO session (id, title, stack_uid, start_date, start_minute, duration_min, repeat_kind, repeat_every,
                              repeat_days, ends_kind, ends_date, ends_count, notes, kind)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)
         ON CONFLICT(id) DO UPDATE SET title = ?2, stack_uid = ?3, start_date = ?4, start_minute = ?5, duration_min = ?6,
             repeat_kind = ?7, repeat_every = ?8, repeat_days = ?9, ends_kind = ?10, ends_date = ?11, ends_count = ?12,
             notes = ?13, kind = ?14",
        params![
            id, s.title, s.stack.map(format_ulid), format_date(s.start.date), s.start.minute, s.duration_min, kind,
            every, days, ends, ends_date, ends_count, s.notes, event_kind_name(s.kind)
        ],
    )
    .map_err(sql_err)?;
    tx.execute("DELETE FROM session_cancelled WHERE session_id = ?1", [&id])
        .map_err(sql_err)?;
    for d in &s.cancelled {
        tx.execute(
            "INSERT OR IGNORE INTO session_cancelled (session_id, date) VALUES (?1, ?2)",
            params![id, format_date(*d)],
        )
        .map_err(sql_err)?;
    }
    tx.execute("DELETE FROM session_reminder WHERE session_id = ?1", [&id])
        .map_err(sql_err)?;
    for m in &s.reminders {
        tx.execute(
            "INSERT OR IGNORE INTO session_reminder (session_id, minutes_before) VALUES (?1, ?2)",
            params![id, m],
        )
        .map_err(sql_err)?;
    }
    tx.commit().map_err(sql_err)
}

/// Delete a session; returns whether it existed.
pub fn delete_session(conn: &Connection, id: Uid) -> Result<bool, StoreError> {
    conn.execute("DELETE FROM session WHERE id = ?1", [format_ulid(id)])
        .map(|n| n > 0)
        .map_err(sql_err)
}
