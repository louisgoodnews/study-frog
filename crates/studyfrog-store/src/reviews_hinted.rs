//! The times of the reviews made with their item's hint opened (DEC-0097). The familiarity fold reads them to take
//! off the hint's share (DEC-0091).

use rusqlite::Connection;
use std::collections::HashMap;
use studyfrog_core::time::UnixMs;
use studyfrog_core::uid::Uid;
use studyfrog_md::ulid::{format_ulid, parse_ulid};

use crate::error::{StoreError, sql_err};

/// The times of the hinted reviews an item has in one stack, oldest first.
pub fn load_hinted_in(
    conn: &Connection,
    (item, stack): (Uid, Uid),
) -> Result<Vec<UnixMs>, StoreError> {
    let mut stmt = conn
        .prepare(
            "SELECT at_ms FROM review WHERE item_uid = ?1 AND stack_uid = ?2 AND hinted = 1 ORDER BY at_ms, id",
        )
        .map_err(sql_err)?;
    let rows = stmt
        .query_map([format_ulid(item), format_ulid(stack)], |r| {
            r.get::<_, i64>(0)
        })
        .map_err(sql_err)?;
    rows.map(|at| at.map(UnixMs).map_err(sql_err)).collect()
}

/// Hinted review times keyed by item and stack, oldest first.
pub type HintedByStack = HashMap<(Uid, Uid), Vec<UnixMs>>;

/// The times of the hinted reviews of every item, by item and stack, oldest first.
pub fn load_hinted_by_stack(conn: &Connection) -> Result<HintedByStack, StoreError> {
    let mut stmt = conn
        .prepare(
            "SELECT item_uid, stack_uid, at_ms FROM review WHERE hinted = 1 ORDER BY at_ms, id",
        )
        .map_err(sql_err)?;
    let rows = stmt
        .query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, i64>(2)?,
            ))
        })
        .map_err(sql_err)?;
    let mut out: HashMap<(Uid, Uid), Vec<UnixMs>> = HashMap::new();
    for row in rows {
        let (item, stack, at) = row.map_err(sql_err)?;
        let key = (parse_id(&item)?, parse_id(&stack)?);
        out.entry(key).or_default().push(UnixMs(at));
    }
    Ok(out)
}

/// The times of the hinted ratings of every item, once per rating (the primary stack's rows, as `review_once`).
pub fn load_hinted_once(conn: &Connection) -> Result<HashMap<Uid, Vec<UnixMs>>, StoreError> {
    let mut stmt = conn
        .prepare("SELECT item_uid, at_ms FROM review_once WHERE hinted = 1 ORDER BY at_ms, id")
        .map_err(sql_err)?;
    let rows = stmt
        .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?)))
        .map_err(sql_err)?;
    let mut out: HashMap<Uid, Vec<UnixMs>> = HashMap::new();
    for row in rows {
        let (item, at) = row.map_err(sql_err)?;
        out.entry(parse_id(&item)?).or_default().push(UnixMs(at));
    }
    Ok(out)
}

/// Reads a stored ULID, or reports the row as corrupt.
fn parse_id(text: &str) -> Result<Uid, StoreError> {
    parse_ulid(text).ok_or_else(|| StoreError::Corrupt(format!("ulid: {text:?}")))
}
