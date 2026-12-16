//! Storage for the card and question conversion (STORY-0329): the conversion log, and the first-try outcomes of one
//! item by the format it had. Plain reads and writes; the rules live in `studyfrog-core` and `studyfrog-service`.

use rusqlite::{Connection, params};
use studyfrog_core::format_fit::{FitFormat, fit_format_from_name, fit_format_name};
use studyfrog_core::uid::Uid;

use crate::error::{StoreError, sql_err};

/// One logged conversion: the item, the formats on each side and the run it was made in, if any.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Conversion<'a> {
    /// The deck (stack folder) the item belongs to.
    pub folder: &'a str,
    /// The item.
    pub item: Uid,
    /// The format before the conversion.
    pub from: FitFormat,
    /// The format after the conversion.
    pub to: FitFormat,
    /// The run the conversion was made in, when there is one.
    pub run: Option<Uid>,
    /// When the conversion was made, in Unix milliseconds.
    pub now_ms: i64,
}

/// Log one conversion.
pub fn insert_conversion(conn: &Connection, c: &Conversion<'_>) -> Result<(), StoreError> {
    conn.execute(
        "INSERT INTO format_conversion (folder, item_uid, from_format, to_format, run_uid, converted_at_ms)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![
            c.folder,
            c.item.0.to_string(),
            fit_format_name(c.from),
            fit_format_name(c.to),
            c.run.map(|r| r.0.to_string()),
            c.now_ms
        ],
    )
    .map_err(sql_err)?;
    Ok(())
}

/// The number of conversions logged for one item in a deck.
pub fn conversion_count(conn: &Connection, folder: &str, item: Uid) -> Result<usize, StoreError> {
    let n: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM format_conversion WHERE folder = ?1 AND item_uid = ?2",
            params![folder, item.0.to_string()],
            |r| r.get(0),
        )
        .map_err(sql_err)?;
    Ok(usize::try_from(n).unwrap_or(0))
}

/// The first-try outcomes of one item in a deck as (format, correct), in the order logged. Outcomes without an item
/// format (logged before the format-fit report existed) are left out.
pub fn item_first_tries(
    conn: &Connection,
    folder: &str,
    item: Uid,
) -> Result<Vec<(FitFormat, bool)>, StoreError> {
    let mut stmt = conn
        .prepare(
            "SELECT item_format, first_try_correct FROM format_outcome
             WHERE folder = ?1 AND item_uid = ?2 AND kind = 'first_try' AND item_format IS NOT NULL ORDER BY id",
        )
        .map_err(sql_err)?;
    let rows = stmt
        .query_map(params![folder, item.0.to_string()], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?))
        })
        .map_err(sql_err)?;
    let mut out = Vec::new();
    for row in rows {
        let (format, correct) = row.map_err(sql_err)?;
        if let Some(format) = fit_format_from_name(&format) {
            out.push((format, correct != 0));
        }
    }
    Ok(out)
}
