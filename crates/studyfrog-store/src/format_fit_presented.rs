//! The format an item is presented in during a run, and its deck folder (STORY-0329). Plain reads: the last
//! conversion of the item in that run, else the item's own card or question kind.

use rusqlite::{Connection, OptionalExtension, params};
use studyfrog_core::format_fit::{FitFormat, fit_format_from_name};
use studyfrog_core::uid::Uid;

use crate::error::{StoreError, sql_err};

/// The format `item` was presented in during `run`: its last conversion in that run, else its own format. `None`
/// for an item that is neither a card nor a question (a note, stack or diary entry).
pub fn presented_fit(
    conn: &Connection,
    run: Uid,
    item: Uid,
) -> Result<Option<FitFormat>, StoreError> {
    let uid = item.0.to_string();
    let indexed = studyfrog_md::ulid::format_ulid(item);
    let converted: Option<String> = conn
        .query_row(
            "SELECT to_format FROM format_conversion WHERE run_uid = ?1 AND item_uid = ?2 ORDER BY id DESC LIMIT 1",
            params![run.0.to_string(), uid],
            |r| r.get(0),
        )
        .optional()
        .map_err(sql_err)?;
    if let Some(name) = converted {
        return Ok(fit_format_from_name(&name));
    }
    let kind: Option<String> = conn
        .query_row(
            "SELECT kind FROM item WHERE uid = ?1",
            params![indexed],
            |r| r.get(0),
        )
        .optional()
        .map_err(sql_err)?;
    Ok(kind.as_deref().and_then(fit_format_from_name))
}

/// The deck folder of an item (its stack path), if the index holds it.
pub fn item_folder(conn: &Connection, item: Uid) -> Result<Option<String>, StoreError> {
    conn.query_row(
        "SELECT stack_path FROM item WHERE uid = ?1",
        params![studyfrog_md::ulid::format_ulid(item)],
        |r| r.get(0),
    )
    .optional()
    .map_err(sql_err)
}
