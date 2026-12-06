//! SM-2 state per item and stack: one row each, read and written one at a time or all at once.

use std::collections::HashMap;

use rusqlite::{Connection, params};
use studyfrog_core::memory::Sm2State;
use studyfrog_core::time::UnixMs;
use studyfrog_core::uid::Uid;
use studyfrog_md::ulid::{format_ulid, parse_ulid};

use crate::error::{StoreError, sql_err};
use crate::schedule::StoredSm2;

/// The SM-2 state of one item in one stack, if it has been scheduled there with SM-2.
pub fn load_sm2_state_in(
    conn: &Connection,
    (item, stack): (Uid, Uid),
) -> Result<Option<StoredSm2>, StoreError> {
    let sql = "SELECT ease, repetitions, interval_days, due_ms, last_review_ms FROM sm2_state \
               WHERE item_uid = ?1 AND stack_uid = ?2";
    let found = conn.query_row(sql, [format_ulid(item), format_ulid(stack)], sm2_row);
    match found {
        Ok(stored) => Ok(Some(stored)),
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
        Err(e) => Err(sql_err(e)),
    }
}

/// Reads one SM-2 row (ease, repetitions, interval, due and last review) into a stored state.
fn sm2_row(r: &rusqlite::Row) -> rusqlite::Result<StoredSm2> {
    Ok(StoredSm2 {
        state: Sm2State {
            ease: r.get(0)?,
            repetitions: r.get(1)?,
            interval_days: r.get(2)?,
        },
        due: UnixMs(r.get(3)?),
        last_review: UnixMs(r.get(4)?),
    })
}

/// Insert or replace the SM-2 state of an item in one stack.
pub fn save_sm2_state_in(
    conn: &Connection,
    (item, stack): (Uid, Uid),
    m: &StoredSm2,
) -> Result<(), StoreError> {
    conn.prepare_cached(
        "INSERT INTO sm2_state (item_uid, ease, repetitions, interval_days, due_ms, last_review_ms, stack_uid)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
         ON CONFLICT(item_uid, stack_uid) DO UPDATE SET ease = ?2, repetitions = ?3, interval_days = ?4, due_ms = ?5,
             last_review_ms = ?6",
    )
    .and_then(|mut s| {
        s.execute(params![format_ulid(item), m.state.ease, m.state.repetitions, m.state.interval_days, m.due.0, m.last_review.0, format_ulid(stack)])
    })
    .map(drop)
    .map_err(sql_err)
}

/// Every item's SM-2 state, keyed by item, read from the primary table.
pub(crate) fn all_sm2(conn: &Connection) -> Result<HashMap<Uid, StoredSm2>, StoreError> {
    let sql = "SELECT ease, repetitions, interval_days, due_ms, last_review_ms, item_uid FROM sm2_primary";
    let mut stmt = conn.prepare(sql).map_err(sql_err)?;
    let rows = stmt
        .query_map([], |r| Ok((sm2_row(r)?, r.get::<_, String>(5)?)))
        .map_err(sql_err)?;
    let mut all = HashMap::new();
    for row in rows {
        let (stored, id) = row.map_err(sql_err)?;
        let uid = parse_ulid(&id).ok_or_else(|| StoreError::Corrupt(format!("ulid: {id:?}")))?;
        all.insert(uid, stored);
    }
    Ok(all)
}
