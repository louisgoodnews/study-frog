//! Reading sessions back with their cancelled dates and reminders.

use super::codec::corrupt;
use crate::error::{StoreError, sql_err};
use rusqlite::{Connection, Row};
use studyfrog_calendar::session::{Ends, Repeat, Session, event_kind_from_name};
use studyfrog_core::civil::{LocalTime, parse_date};
use studyfrog_md::ulid::parse_ulid;

/// One `session` row as read from SQLite, before the repeat and end rules are rebuilt.
struct Raw {
    id: String,
    title: String,
    stack: Option<String>,
    date: String,
    minute: u16,
    duration: u16,
    kind: String,
    every: u16,
    days: u8,
    ends: String,
    ends_date: Option<String>,
    ends_count: Option<u32>,
    notes: String,
    entry_kind: String,
}

/// Map one `session` row, selected in the order of `load_sessions`, to a [`Raw`].
fn raw(r: &Row) -> rusqlite::Result<Raw> {
    Ok(Raw {
        id: r.get(0)?,
        title: r.get(1)?,
        stack: r.get(2)?,
        date: r.get(3)?,
        minute: r.get(4)?,
        duration: r.get(5)?,
        kind: r.get(6)?,
        every: r.get(7)?,
        days: r.get(8)?,
        ends: r.get(9)?,
        ends_date: r.get(10)?,
        ends_count: r.get(11)?,
        notes: r.get(12)?,
        entry_kind: r.get(13)?,
    })
}

/// Rebuild a [`Session`] from its row, its cancelled dates and its reminders.
fn session_of(
    r: Raw,
    cancelled: Vec<studyfrog_core::civil::Date>,
    reminders: Vec<u32>,
) -> Result<Session, StoreError> {
    let repeat = match r.kind.as_str() {
        "never" => Repeat::Never,
        "daily" => Repeat::Daily { every: r.every },
        "weekly" => Repeat::Weekly {
            every: r.every,
            days: r.days,
        },
        "monthly" => Repeat::Monthly { every: r.every },
        other => return Err(corrupt("repeat_kind", other)),
    };
    let ends = match (r.ends.as_str(), &r.ends_date, r.ends_count) {
        ("forever", _, _) => Ends::Forever,
        ("on", Some(d), _) => Ends::On(parse_date(d).ok_or_else(|| corrupt("ends_date", d))?),
        ("after", _, Some(n)) => Ends::After(n),
        _ => return Err(corrupt("ends", &r.ends)),
    };
    Ok(Session {
        id: parse_ulid(&r.id).ok_or_else(|| corrupt("ulid", &r.id))?,
        title: r.title,
        stack: r
            .stack
            .as_deref()
            .map(|s| parse_ulid(s).ok_or_else(|| corrupt("ulid", s)))
            .transpose()?,
        start: LocalTime {
            date: parse_date(&r.date).ok_or_else(|| corrupt("start_date", &r.date))?,
            minute: r.minute,
        },
        duration_min: r.duration,
        repeat,
        ends,
        cancelled,
        notes: r.notes,
        kind: event_kind_from_name(&r.entry_kind).ok_or_else(|| corrupt("kind", &r.entry_kind))?,
        reminders,
    })
}

/// The cancelled dates of one session, oldest first.
fn cancelled_of(
    conn: &Connection,
    id: &str,
) -> Result<Vec<studyfrog_core::civil::Date>, StoreError> {
    let mut stmt = conn
        .prepare("SELECT date FROM session_cancelled WHERE session_id = ?1 ORDER BY date")
        .map_err(sql_err)?;
    let rows = stmt
        .query_map([id], |r| r.get::<_, String>(0))
        .map_err(sql_err)?;
    rows.map(|d| {
        let d = d.map_err(sql_err)?;
        parse_date(&d).ok_or_else(|| corrupt("cancelled date", &d))
    })
    .collect()
}

/// The reminder offsets, in minutes before the start, of one session.
fn reminders_of(conn: &Connection, id: &str) -> Result<Vec<u32>, StoreError> {
    let sql =
        "SELECT minutes_before FROM session_reminder WHERE session_id = ?1 ORDER BY minutes_before";
    let mut stmt = conn.prepare(sql).map_err(sql_err)?;
    let rows = stmt
        .query_map([id], |r| r.get::<_, u32>(0))
        .map_err(sql_err)?;
    rows.collect::<Result<_, _>>().map_err(sql_err)
}

/// Every session, ordered by start.
pub fn load_sessions(conn: &Connection) -> Result<Vec<Session>, StoreError> {
    let sql = "SELECT id, title, stack_uid, start_date, start_minute, duration_min, repeat_kind, repeat_every, repeat_days,
                      ends_kind, ends_date, ends_count, notes, kind FROM session ORDER BY start_date, start_minute, id";
    let mut stmt = conn.prepare(sql).map_err(sql_err)?;
    let rows: Vec<Raw> = stmt
        .query_map([], raw)
        .map_err(sql_err)?
        .collect::<Result<_, _>>()
        .map_err(sql_err)?;
    rows.into_iter()
        .map(|r| {
            let cancelled = cancelled_of(conn, &r.id)?;
            let reminders = reminders_of(conn, &r.id)?;
            session_of(r, cancelled, reminders)
        })
        .collect()
}
