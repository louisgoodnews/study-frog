//! Appending run events, numbered in sequence.

use crate::error::{StoreError, sql_err};
use rusqlite::{Connection, params};
use studyfrog_core::event::{RunEvent, event_name, event_payload};
use studyfrog_core::uid::Uid;
use studyfrog_md::ulid::format_ulid;

/// Append events to the log.
pub fn append_events(conn: &Connection, events: &[RunEvent]) -> Result<(), StoreError> {
    let mut stmt = conn
        .prepare_cached(
            "INSERT INTO run_event (run_uid, seq, t_ms, item_uid, kind, payload) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        )
        .map_err(sql_err)?;
    for e in events {
        let item = e.item.map(format_ulid);
        stmt.execute(params![
            format_ulid(e.run),
            e.seq,
            e.t_ms,
            item,
            event_name(&e.kind),
            event_payload(&e.kind)
        ])
        .map_err(sql_err)?;
    }
    Ok(())
}

/// The number the next event of `run` takes: one past the highest stored, or 0.
pub(super) fn next_seq(conn: &Connection, run: Uid) -> Result<u32, StoreError> {
    conn.query_row(
        "SELECT COALESCE(MAX(seq) + 1, 0) FROM run_event WHERE run_uid = ?1",
        [format_ulid(run)],
        |r| r.get(0),
    )
    .map_err(sql_err)
}

/// Append events, numbering each from its run's stored log. The caller's `seq` is only an order
/// hint: a screen that counts on its own (after the vault was reopened, or after a recovery wrote a
/// `run_aborted`) can no longer repeat a number. Call inside the caller's transaction. Returns the
/// events as stored.
pub fn append_events_numbered(
    conn: &Connection,
    events: &[RunEvent],
) -> Result<Vec<RunEvent>, StoreError> {
    let mut stored = Vec::with_capacity(events.len());
    for e in events {
        let numbered = RunEvent {
            seq: next_seq(conn, e.run)?,
            ..e.clone()
        };
        append_events(conn, std::slice::from_ref(&numbered))?;
        stored.push(numbered);
    }
    Ok(stored)
}
