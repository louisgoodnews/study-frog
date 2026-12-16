//! A created item with its board card and its deadline, and the warnings for what did not work.

use crate::create::IdSource;
use crate::create_more::{Created, NewItem, create_item};
use crate::session::{ServiceError, VaultInfo, VaultSession};

use super::board::add_to_board;
use super::due::{DueDate, add_deadline};

/// What [`create_tracked`] made.
#[derive(Debug, Clone, PartialEq)]
pub struct Tracked {
    /// Fresh view of the vault.
    pub info: VaultInfo,
    /// The new item.
    pub created: Created,
    /// What could not be added to the board or the calendar, in words for the user.
    pub warnings: Vec<String>,
}

/// Create an item, then give it a board card and, for an item with a due date, a calendar deadline.
/// The item is kept even when the follow-ups fail; the failures come back as warnings.
pub fn create_tracked(
    session: &mut VaultSession,
    item: &NewItem<'_>,
    due: Option<&DueDate>,
    ids: IdSource,
) -> Result<Tracked, ServiceError> {
    let (info, created) = create_item(session, item, ids)?;
    let mut warnings = Vec::new();
    if let Err(e) = add_to_board(session, &info, (item.kind, &created, item.parent), ids) {
        warnings.push(format!("it was not added to the board: {e}"));
    }
    if let Some(due) = due
        && let Err(e) = add_deadline(session, &info, (item.kind, &created, item.parent), due, ids)
    {
        warnings.push(format!("the due date was not added to the calendar: {e}"));
    }
    Ok(Tracked {
        info,
        created,
        warnings,
    })
}
