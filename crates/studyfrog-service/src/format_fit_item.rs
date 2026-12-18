//! The format-fit lines of one item (STORY-0329): its first tries by format, with the sample size of each format, for the
//! item page. Reads the outcome log and the report's copy; no item is written.

use rusqlite::Connection;
use studyfrog_core::uid::Uid;
use studyfrog_report::format_fit::fit_lines;
use studyfrog_store::error::StoreError;
use studyfrog_store::format_fit::item_first_tries;
use studyfrog_store::format_fit_presented::item_folder;

/// The format-fit rows of an item as (format name, copy), in the fixed format order. Empty when the index does not hold
/// the item.
pub fn item_fit_lines(conn: &Connection, item: Uid) -> Result<Vec<(String, String)>, StoreError> {
    let Some(folder) = item_folder(conn, item)? else {
        return Ok(Vec::new());
    };
    let tries = item_first_tries(conn, &folder, item)?;
    Ok(fit_lines(&tries))
}
