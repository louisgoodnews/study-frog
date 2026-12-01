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

/// Whether an outcome is the item's first try in the comparison or its delayed recall.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutcomeKind {
    /// The first rating of the item in the comparison.
    FirstTry,
    /// The first scheduled rating after the first try, at or after the due date the scheduler set then.
    Delayed,
}

/// The persisted word of an outcome kind.
fn kind_name(kind: OutcomeKind) -> &'static str {
    match kind {
        OutcomeKind::FirstTry => "first_try",
        OutcomeKind::Delayed => "delayed",
    }
}

/// One outcome to log. Optional fields are `None` where the source does not have them (for example, a
/// delayed recall has no latency logged and sets no due date).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OutcomeRow<'a> {
    /// The deck (stack folder) the comparison belongs to.
    pub folder: &'a str,
    /// The item.
    pub item: Uid,
    /// The format the item was presented in.
    pub format: ComparedFormat,
    /// Right (not "again") on this rating.
    pub correct: bool,
    /// First try or delayed recall.
    pub kind: OutcomeKind,
    /// The run the rating was made in, when there is one.
    pub run: Option<Uid>,
    /// Milliseconds from the item being shown to its first response, when the run measured it.
    pub latency_ms: Option<u32>,
    /// For a first try: when the scheduler made the item due next, in Unix milliseconds.
    pub due_ms: Option<i64>,
    /// When the outcome was logged.
    pub now_ms: i64,
}

/// Log one outcome.
pub fn insert_outcome_row(conn: &Connection, row: &OutcomeRow<'_>) -> Result<(), StoreError> {
    conn.execute(
        "INSERT INTO format_outcome (folder, item_uid, format, first_try_correct, recorded_at_ms, kind, run_uid, latency_ms, due_ms)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![
            row.folder,
            row.item.0.to_string(),
            compared_format_name(row.format),
            i64::from(row.correct),
            row.now_ms,
            kind_name(row.kind),
            row.run.map(|r| r.0.to_string()),
            row.latency_ms,
            row.due_ms
        ],
    )
    .map_err(sql_err)?;
    Ok(())
}

/// Record whether an item was right on the first try in its assigned format, with no run and no latency.
pub fn insert_outcome(
    conn: &Connection,
    folder: &str,
    item: Uid,
    format: ComparedFormat,
    first_try_correct: bool,
    now_ms: i64,
) -> Result<(), StoreError> {
    insert_outcome_row(
        conn,
        &OutcomeRow {
            folder,
            item,
            format,
            correct: first_try_correct,
            kind: OutcomeKind::FirstTry,
            run: None,
            latency_ms: None,
            due_ms: None,
            now_ms,
        },
    )
}

/// Every outcome of `kind` in `folder` as (format, correct), in the order logged.
pub fn load_outcomes(
    conn: &Connection,
    folder: &str,
    kind: OutcomeKind,
) -> Result<Vec<(ComparedFormat, bool)>, StoreError> {
    let mut stmt = conn
        .prepare(
            "SELECT format, first_try_correct FROM format_outcome WHERE folder = ?1 AND kind = ?2 ORDER BY id",
        )
        .map_err(sql_err)?;
    let rows = stmt
        .query_map(params![folder, kind_name(kind)], |r| {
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
