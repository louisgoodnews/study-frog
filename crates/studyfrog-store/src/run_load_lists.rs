//! Loading the lists of a run (filter kinds, stacks and tags, queue) and its event log.

use rusqlite::Connection;
use studyfrog_core::event::{RunEvent, event_from_parts};
use studyfrog_core::plan::item_kind_from_name;
use studyfrog_core::uid::Uid;
use studyfrog_md::ulid::format_ulid;

use crate::error::{StoreError, sql_err};
use crate::runs::{corrupt, uid_of};

/// Ordered text column of a `run_filter_*` table.
fn load_list(
    conn: &Connection,
    table: &str,
    column: &str,
    run: Uid,
) -> Result<Vec<String>, StoreError> {
    let sql = format!("SELECT {column} FROM {table} WHERE run_uid = ?1 ORDER BY pos");
    let mut stmt = conn.prepare(&sql).map_err(sql_err)?;
    let rows = stmt
        .query_map([format_ulid(run)], |r| r.get(0))
        .map_err(sql_err)?;
    rows.collect::<Result<_, _>>().map_err(sql_err)
}

/// The item kinds of a run's filter, in stored order.
pub(crate) fn load_kinds(
    conn: &Connection,
    run: Uid,
) -> Result<Vec<studyfrog_core::plan::ItemKind>, StoreError> {
    let names = load_list(conn, "run_filter_kind", "kind", run)?;
    names
        .iter()
        .map(|n| item_kind_from_name(n).ok_or_else(|| corrupt("kind", n)))
        .collect()
}

/// The stack uids of a run's filter, in stored order.
pub(crate) fn load_stacks(conn: &Connection, run: Uid) -> Result<Vec<Uid>, StoreError> {
    load_list(conn, "run_filter_stack", "stack_uid", run)?
        .iter()
        .map(|t| uid_of(t))
        .collect()
}

/// The tags of a run's filter, in stored order.
pub(crate) fn load_tags(conn: &Connection, run: Uid) -> Result<Vec<String>, StoreError> {
    load_list(conn, "run_filter_tag", "tag", run)
}

/// The item queue of a run, in play order.
pub(crate) fn load_queue(conn: &Connection, run: Uid) -> Result<Vec<Uid>, StoreError> {
    let mut stmt = conn
        .prepare("SELECT item_uid FROM run_queue WHERE run_uid = ?1 ORDER BY pos")
        .map_err(sql_err)?;
    let ids: Vec<String> = stmt
        .query_map([format_ulid(run)], |r| r.get(0))
        .map_err(sql_err)?
        .collect::<Result<_, _>>()
        .map_err(sql_err)?;
    ids.iter().map(|t| uid_of(t)).collect()
}

/// The event log of a run in sequence order.
pub fn load_events(conn: &Connection, run: Uid) -> Result<Vec<RunEvent>, StoreError> {
    let mut stmt = conn
        .prepare("SELECT seq, t_ms, item_uid, kind, payload FROM run_event WHERE run_uid = ?1 ORDER BY seq")
        .map_err(sql_err)?;
    let rows = stmt
        .query_map([format_ulid(run)], |r| {
            Ok((
                r.get::<_, u32>(0)?,
                r.get::<_, u32>(1)?,
                r.get::<_, Option<String>>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, Option<String>>(4)?,
            ))
        })
        .map_err(sql_err)?;
    let mut events = Vec::new();
    for row in rows {
        let (seq, t_ms, item, kind, payload) = row.map_err(sql_err)?;
        let kind =
            event_from_parts(&kind, payload.as_deref()).ok_or_else(|| corrupt("event", &kind))?;
        let item = item.as_deref().map(uid_of).transpose()?;
        events.push(RunEvent {
            run,
            seq,
            t_ms,
            item,
            kind,
        });
    }
    Ok(events)
}
