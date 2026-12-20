//! The reviews with their hinted flag, read for the hint reports (STORY-0326, DEC-0097). They are the rows the
//! retention report reads (`review_once`), with the stack and the hinted column added.

use rusqlite::Connection;
use studyfrog_core::review::{Rating, rating_from_value};
use studyfrog_core::uid::Uid;

use crate::error::{StoreError, sql_err};
use crate::runs::{corrupt, uid_of};

/// One stored review, with the stack it belongs to and whether its hint was opened.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HintRow {
    /// The item.
    pub item: Uid,
    /// The stack of the review.
    pub stack: Uid,
    /// When, in Unix milliseconds.
    pub at_ms: i64,
    /// The rating saved.
    pub rating: Rating,
    /// Days since the item's previous review (0 for its first).
    pub elapsed_days: f32,
    /// True when the item's hint was opened for the step of this review.
    pub hinted: bool,
}

/// Every review with its hinted flag, oldest first.
pub fn load_hint_rows(conn: &Connection) -> Result<Vec<HintRow>, StoreError> {
    let mut stmt = conn
        .prepare("SELECT item_uid, stack_uid, rating, at_ms, elapsed_days, hinted FROM review_once ORDER BY at_ms, id")
        .map_err(sql_err)?;
    let rows = stmt
        .query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, u8>(2)?,
                r.get::<_, i64>(3)?,
                r.get::<_, f32>(4)?,
                r.get::<_, u8>(5)?,
            ))
        })
        .map_err(sql_err)?;
    let mut out = Vec::new();
    for row in rows {
        let (item, stack, rating, at_ms, elapsed_days, hinted) = row.map_err(sql_err)?;
        let hinted = hinted != 0;
        let rating =
            rating_from_value(rating).ok_or_else(|| corrupt("rating", &rating.to_string()))?;
        out.push(HintRow {
            item: uid_of(&item)?,
            stack: uid_of(&stack)?,
            at_ms,
            rating,
            elapsed_days,
            hinted,
        });
    }
    Ok(out)
}
