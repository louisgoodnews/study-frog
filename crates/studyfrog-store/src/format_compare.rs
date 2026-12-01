//! Storage for the opt-in format comparison (STORY-0260): the logged assignment (with its seed) and the first-try
//! outcomes of each item. Plain reads and writes; the rules live in `studyfrog-core` and `studyfrog-service`.

use rusqlite::{Connection, params};
use studyfrog_core::format_compare::{
    ComparedFormat, compared_format_from_name, compared_format_name,
};
use studyfrog_core::uid::Uid;

use crate::error::{StoreError, sql_err};

/// One logged assignment: the item, its format and the seed it was drawn with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Assigned {
    /// The item.
    pub item: Uid,
    /// The format the item was assigned.
    pub format: ComparedFormat,
    /// The seed of the assignment that gave it this format.
    pub seed: u64,
}

/// Log new assignments for `folder`. An item already assigned keeps its first assignment.
pub fn insert_assignments(
    conn: &Connection,
    folder: &str,
    rows: &[(Uid, ComparedFormat)],
    seed: u64,
    now_ms: i64,
) -> Result<(), StoreError> {
    let mut stmt = conn
        .prepare(
            "INSERT OR IGNORE INTO format_assignment (folder, item_uid, seed, format, assigned_at_ms)
             VALUES (?1, ?2, ?3, ?4, ?5)",
        )
        .map_err(sql_err)?;
    for (item, format) in rows {
        stmt.execute(params![
            folder,
            item.0.to_string(),
            seed.to_string(),
            compared_format_name(*format),
            now_ms
        ])
        .map_err(sql_err)?;
    }
    Ok(())
}

/// Every logged assignment of `folder`, ordered by item.
pub fn load_assignments(conn: &Connection, folder: &str) -> Result<Vec<Assigned>, StoreError> {
    let mut stmt = conn
        .prepare("SELECT item_uid, seed, format FROM format_assignment WHERE folder = ?1 ORDER BY item_uid")
        .map_err(sql_err)?;
    let rows = stmt
        .query_map([folder], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
            ))
        })
        .map_err(sql_err)?;
    let mut out = Vec::new();
    for row in rows {
        let (item, seed, format) = row.map_err(sql_err)?;
        let (Ok(item), Ok(seed), Some(format)) = (
            item.parse::<u128>(),
            seed.parse::<u64>(),
            compared_format_from_name(&format),
        ) else {
            continue;
        };
        out.push(Assigned {
            item: Uid(item),
            format,
            seed,
        });
    }
    Ok(out)
}

/// Record whether an item was right on the first try in its assigned format.
pub fn insert_outcome(
    conn: &Connection,
    folder: &str,
    item: Uid,
    format: ComparedFormat,
    first_try_correct: bool,
    now_ms: i64,
) -> Result<(), StoreError> {
    conn.execute(
        "INSERT INTO format_outcome (folder, item_uid, format, first_try_correct, recorded_at_ms)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![
            folder,
            item.0.to_string(),
            compared_format_name(format),
            i64::from(first_try_correct),
            now_ms
        ],
    )
    .map_err(sql_err)?;
    Ok(())
}

/// Every first-try outcome of `folder` as (format, correct).
pub fn load_outcomes(
    conn: &Connection,
    folder: &str,
) -> Result<Vec<(ComparedFormat, bool)>, StoreError> {
    let mut stmt = conn
        .prepare(
            "SELECT format, first_try_correct FROM format_outcome WHERE folder = ?1 ORDER BY id",
        )
        .map_err(sql_err)?;
    let rows = stmt
        .query_map([folder], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?))
        })
        .map_err(sql_err)?;
    let mut out = Vec::new();
    for row in rows {
        let (format, correct) = row.map_err(sql_err)?;
        if let Some(format) = compared_format_from_name(&format) {
            out.push((format, correct != 0));
        }
    }
    Ok(out)
}
