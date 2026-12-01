//! The format each compared item was presented in, per run, and the lookups the outcome log needs (STORY-0260).
//! Plain reads and writes; what a run presents and when an outcome counts live in `studyfrog-service`.

use std::collections::HashMap;

use rusqlite::{Connection, OptionalExtension, params};
use studyfrog_core::format_compare::{
    ComparedFormat, compared_format_from_name, compared_format_name,
};
use studyfrog_core::uid::Uid;

use crate::error::{StoreError, sql_err};

/// The first try of an item in a deck: the run it was in and the due date the scheduler set after it, if the run
/// updated the schedule.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FirstTry {
    /// The run of the first try.
    pub run: Option<Uid>,
    /// When the scheduler made the item due next after the first try, in Unix milliseconds.
    pub due_ms: Option<i64>,
}

/// Log the formats of one run as (item, deck folder, stack, format, seed) rows. Rows for the same run and item
/// are replaced.
pub fn insert_run_formats(
    conn: &Connection,
    run: Uid,
    rows: &[(Uid, String, Uid, ComparedFormat, u64)],
) -> Result<(), StoreError> {
    let mut stmt = conn
        .prepare(
            "INSERT OR REPLACE INTO format_run (run_uid, item_uid, folder, stack_uid, format, seed)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        )
        .map_err(sql_err)?;
    for (item, folder, stack, format, seed) in rows {
        stmt.execute(params![
            run.0.to_string(),
            item.0.to_string(),
            folder,
            stack.0.to_string(),
            compared_format_name(*format),
            seed.to_string()
        ])
        .map_err(sql_err)?;
    }
    Ok(())
}

/// The formats each item of `run` is presented in. Empty for a run without a comparison.
pub fn load_run_formats(
    conn: &Connection,
    run: Uid,
) -> Result<HashMap<Uid, ComparedFormat>, StoreError> {
    let mut stmt = conn
        .prepare("SELECT item_uid, format FROM format_run WHERE run_uid = ?1")
        .map_err(sql_err)?;
    let rows = stmt
        .query_map([run.0.to_string()], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
        })
        .map_err(sql_err)?;
    let mut out = HashMap::new();
    for row in rows {
        let (item, format) = row.map_err(sql_err)?;
        if let (Ok(item), Some(format)) = (item.parse::<u128>(), compared_format_from_name(&format))
        {
            out.insert(Uid(item), format);
        }
    }
    Ok(out)
}

/// The run format of one item in one run, or `None` when the run does not compare it.
pub fn run_format_of(
    conn: &Connection,
    run: Uid,
    item: Uid,
) -> Result<Option<(String, Uid, ComparedFormat)>, StoreError> {
    let row = conn
        .query_row(
            "SELECT folder, stack_uid, format FROM format_run WHERE run_uid = ?1 AND item_uid = ?2",
            params![run.0.to_string(), item.0.to_string()],
            |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                ))
            },
        )
        .optional()
        .map_err(sql_err)?;
    Ok(row.and_then(|(folder, stack, format)| {
        Some((
            folder,
            Uid(stack.parse::<u128>().ok()?),
            compared_format_from_name(&format)?,
        ))
    }))
}

/// The first try of `item` in `folder`, if it has one.
pub fn first_try_of(
    conn: &Connection,
    folder: &str,
    item: Uid,
) -> Result<Option<FirstTry>, StoreError> {
    let row = conn
        .query_row(
            "SELECT run_uid, due_ms FROM format_outcome
             WHERE folder = ?1 AND item_uid = ?2 AND kind = 'first_try' ORDER BY id LIMIT 1",
            params![folder, item.0.to_string()],
            |r| Ok((r.get::<_, Option<String>>(0)?, r.get::<_, Option<i64>>(1)?)),
        )
        .optional()
        .map_err(sql_err)?;
    Ok(row.map(|(run, due_ms)| FirstTry {
        run: run.and_then(|r| r.parse::<u128>().ok()).map(Uid),
        due_ms,
    }))
}

/// Whether `item` already has its delayed recall in `folder`.
pub fn has_delayed(conn: &Connection, folder: &str, item: Uid) -> Result<bool, StoreError> {
    let n: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM format_outcome WHERE folder = ?1 AND item_uid = ?2 AND kind = 'delayed'",
            params![folder, item.0.to_string()],
            |r| r.get(0),
        )
        .map_err(sql_err)?;
    Ok(n > 0)
}
