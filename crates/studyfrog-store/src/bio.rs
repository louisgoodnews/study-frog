//! SQLite CRUD for `bio_event` (`EPIC-078`).

use rusqlite::{Connection, params};
use studyfrog_core::bio::{BioEvent, bio_kind_from_name, bio_kind_name};
use studyfrog_core::time::UnixMs;
use studyfrog_md::ulid::{format_ulid, parse_ulid};

use crate::error::{StoreError, sql_err};

/// Insert a new [`BioEvent`] into `bio_event`.
pub fn insert_bio_event(conn: &Connection, ev: &BioEvent) -> Result<(), StoreError> {
    conn.execute(
        "INSERT INTO bio_event (uid, kind, at_ms, end_ms, label, amount, note)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![
            format_ulid(ev.uid),
            bio_kind_name(ev.kind),
            ev.at_ms.0,
            ev.end_ms.map(|t| t.0),
            ev.label,
            ev.amount,
            ev.note,
        ],
    )
    .map_err(sql_err)?;
    Ok(())
}

/// Update an existing [`BioEvent`] by `uid`.
pub fn update_bio_event(conn: &Connection, ev: &BioEvent) -> Result<bool, StoreError> {
    let n = conn
        .execute(
            "UPDATE bio_event SET kind = ?2, at_ms = ?3, end_ms = ?4, label = ?5, amount = ?6, note = ?7
             WHERE uid = ?1",
            params![
                format_ulid(ev.uid),
                bio_kind_name(ev.kind),
                ev.at_ms.0,
                ev.end_ms.map(|t| t.0),
                ev.label,
                ev.amount,
                ev.note,
            ],
        )
        .map_err(sql_err)?;
    Ok(n > 0)
}

/// Delete a [`BioEvent`] by `uid`.
pub fn delete_bio_event(conn: &Connection, uid_str: &str) -> Result<bool, StoreError> {
    let n = conn
        .execute("DELETE FROM bio_event WHERE uid = ?1", params![uid_str])
        .map_err(sql_err)?;
    Ok(n > 0)
}

/// List recent [`BioEvent`]s newest-first, optionally bounded by `since_ms` and `limit`.
pub fn list_bio_events(
    conn: &Connection,
    since_ms: Option<i64>,
    limit: usize,
) -> Result<Vec<BioEvent>, StoreError> {
    let min_ms = since_ms.unwrap_or(i64::MIN);
    let mut stmt = conn
        .prepare(
            "SELECT uid, kind, at_ms, end_ms, label, amount, note
             FROM bio_event
             WHERE at_ms >= ?1
             ORDER BY at_ms DESC
             LIMIT ?2",
        )
        .map_err(sql_err)?;
    let rows = stmt
        .query_map(params![min_ms, limit.max(1) as i64], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, i64>(2)?,
                r.get::<_, Option<i64>>(3)?,
                r.get::<_, Option<String>>(4)?,
                r.get::<_, Option<String>>(5)?,
                r.get::<_, Option<String>>(6)?,
            ))
        })
        .map_err(sql_err)?;

    let mut out = Vec::new();
    for row in rows {
        let (uid_s, kind_s, at_ms, end_ms, label, amount, note) = row.map_err(sql_err)?;
        let Some(uid) = parse_ulid(&uid_s) else {
            continue;
        };
        let Some(kind) = bio_kind_from_name(&kind_s) else {
            continue;
        };
        out.push(BioEvent {
            uid,
            kind,
            at_ms: UnixMs(at_ms),
            end_ms: end_ms.map(UnixMs),
            label,
            amount,
            note,
        });
    }
    Ok(out)
}
