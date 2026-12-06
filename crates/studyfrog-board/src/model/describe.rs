//! Refusals worded for the user.

use super::query::find_column;
use super::types::{Board, BoardError};
use studyfrog_core::uid::Uid;

/// A refusal in words for the user.
pub fn describe_error(b: &Board, e: &BoardError) -> String {
    let name = |id: Uid| {
        find_column(b, id)
            .map_or("that column", |i| b.columns[i].name.as_str())
            .to_owned()
    };
    match e {
        BoardError::WipLimit { column, limit } => {
            format!(
                "\"{}\" is full: its work-in-progress limit is {limit}.",
                name(*column)
            )
        }
        BoardError::NoSuchCard(_) => "That card no longer exists.".to_owned(),
        BoardError::NoSuchColumn(_) => "That column no longer exists.".to_owned(),
        BoardError::AtLastColumn => "The card is already in the last column.".to_owned(),
        BoardError::AtFirstColumn => "The card is already in the first column.".to_owned(),
        BoardError::DuplicateId(_) => "That id is already in use.".to_owned(),
        BoardError::LastRemainingColumn => "The last column cannot be removed.".to_owned(),
    }
}
