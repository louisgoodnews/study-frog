//! The first tries of one run, each with the item's format and any conversion made in that run (STORY-0329
//! criterion 7). Plain reads; the grouping and the rule live in `studyfrog-service` and `studyfrog-report`.

use rusqlite::{Connection, params};
use studyfrog_core::format_fit::{FitFormat, fit_format_from_name};
use studyfrog_core::uid::Uid;

use crate::error::{StoreError, sql_err};

/// One first try made in a run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RunFirstTry {
    /// The item.
    pub item: Uid,
    /// The format the item was shown in at the rating.
    pub item_format: FitFormat,
    /// Right on the first try.
    pub correct: bool,
    /// Milliseconds from the item being shown to the first response, when measured.
    pub latency_ms: Option<u32>,
    /// When the rating was made, in Unix milliseconds.
    pub at_ms: i64,
    /// The (from, to) formats of the item's conversion in this run, when it was converted.
    pub conversion: Option<(FitFormat, FitFormat)>,
}

/// The first tries of a run in the order logged. Rows without an item format are left out.
pub fn run_first_tries(conn: &Connection, run: Uid) -> Result<Vec<RunFirstTry>, StoreError> {
    let sql =
        "SELECT o.item_uid, o.item_format, o.first_try_correct, o.latency_ms, o.recorded_at_ms,
            (SELECT c.from_format FROM format_conversion c
               WHERE c.item_uid = o.item_uid AND c.run_uid = o.run_uid ORDER BY c.id LIMIT 1),
            (SELECT c.to_format FROM format_conversion c
               WHERE c.item_uid = o.item_uid AND c.run_uid = o.run_uid ORDER BY c.id LIMIT 1)
         FROM format_outcome o
         WHERE o.run_uid = ?1 AND o.kind = 'first_try' AND o.item_format IS NOT NULL
         ORDER BY o.id";
    let mut stmt = conn.prepare(sql).map_err(sql_err)?;
    let rows = stmt
        .query_map(params![run.0.to_string()], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, i64>(2)?,
                r.get::<_, Option<u32>>(3)?,
                r.get::<_, i64>(4)?,
                r.get::<_, Option<String>>(5)?,
                r.get::<_, Option<String>>(6)?,
            ))
        })
        .map_err(sql_err)?;
    let mut out = Vec::new();
    for row in rows {
        let (item, format, correct, latency_ms, at_ms, from, to) = row.map_err(sql_err)?;
        let corrupt = || StoreError::Corrupt(format!("format outcome of {item}"));
        let item_uid = item.parse::<u128>().map(Uid).map_err(|_| corrupt())?;
        let item_format = fit_format_from_name(&format).ok_or_else(corrupt)?;
        let conversion = from
            .as_deref()
            .and_then(fit_format_from_name)
            .zip(to.as_deref().and_then(fit_format_from_name));
        out.push(RunFirstTry {
            item: item_uid,
            item_format,
            correct: correct != 0,
            latency_ms,
            at_ms,
            conversion,
        });
    }
    Ok(out)
}
