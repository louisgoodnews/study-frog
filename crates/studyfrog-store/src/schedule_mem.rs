//! FSRS memory state per item and stack: one row each, read and written one at a time or all at once.

use std::collections::HashMap;

use rusqlite::{Connection, params};
use studyfrog_core::memory::MemState;
use studyfrog_core::time::UnixMs;
use studyfrog_core::uid::Uid;
use studyfrog_md::ulid::{format_ulid, parse_ulid};

use crate::error::{StoreError, sql_err};
use crate::schedule::StoredMem;

/// One FSRS row as read from the table: stability, difficulty, due and last review.
type MemRow = (f32, f32, i64, i64);

/// Builds a stored memory state from one row.
fn mem_of((stability, difficulty, due, last): MemRow) -> StoredMem {
    StoredMem {
        state: MemState {
            stability,
            difficulty,
        },
        due: UnixMs(due),
        last_review: UnixMs(last),
    }
}

/// The memory state of one item in one stack, if it has been scheduled there.
pub fn load_mem_state_in(
    conn: &Connection,
    (item, stack): (Uid, Uid),
) -> Result<Option<StoredMem>, StoreError> {
    let sql = "SELECT stability, difficulty, due_ms, last_review_ms FROM mem_state \
               WHERE item_uid = ?1 AND stack_uid = ?2";
    let found = conn.query_row(sql, [format_ulid(item), format_ulid(stack)], |r| {
        Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))
    });
    match found {
        Ok(row) => Ok(Some(mem_of(row))),
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
        Err(e) => Err(sql_err(e)),
    }
}

/// Insert or replace the memory state of an item in one stack.
pub fn save_mem_state_in(
    conn: &Connection,
    (item, stack): (Uid, Uid),
    m: &StoredMem,
) -> Result<(), StoreError> {
    conn.prepare_cached(
        "INSERT INTO mem_state (item_uid, stack_uid, stability, difficulty, due_ms, last_review_ms) VALUES (?1, ?6, ?2, ?3, ?4, ?5)
         ON CONFLICT(item_uid, stack_uid) DO UPDATE SET stability = ?2, difficulty = ?3, due_ms = ?4, last_review_ms = ?5",
    )
    .and_then(|mut s| s.execute(params![format_ulid(item), m.state.stability, m.state.difficulty, m.due.0, m.last_review.0, format_ulid(stack)]))
    .map(drop)
    .map_err(sql_err)
}

/// The FSRS state of every item in its primary stack, for building queues.
pub fn load_all_mem_states(conn: &Connection) -> Result<HashMap<Uid, StoredMem>, StoreError> {
    let mut stmt = conn
        .prepare("SELECT item_uid, stability, difficulty, due_ms, last_review_ms FROM mem_primary")
        .map_err(sql_err)?;
    let rows = stmt
        .query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                (r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?),
            ))
        })
        .map_err(sql_err)?;
    let mut all = HashMap::new();
    for row in rows {
        let (id, mem) = row.map_err(sql_err)?;
        let uid = parse_ulid(&id).ok_or_else(|| StoreError::Corrupt(format!("ulid: {id:?}")))?;
        all.insert(uid, mem_of(mem));
    }
    Ok(all)
}
