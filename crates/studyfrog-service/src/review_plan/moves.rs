//! Moving the planned reviews of items to another day, and putting them back as they were.

use studyfrog_core::civil::{date_from_days, format_date};
use studyfrog_core::time::UnixMs;
use studyfrog_core::uid::Uid;
use studyfrog_store::due_dates::{Dues, load_dues_in, set_dues_in};
use studyfrog_store::overview::{StackRow, load_overview};

use crate::library_rows::exams;
use crate::session::{ServiceError, VaultSession};
use crate::timezone::{local_day_of, local_day_start};

/// An item's due dates before a move, to put back.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Prior {
    /// The item.
    pub item: Uid,
    /// The stack whose schedule was moved.
    pub stack: Uid,
    /// What its states said.
    pub dues: Dues,
}

/// What a move did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Moved {
    /// How many items now fall due on the new day.
    pub moved: usize,
    /// How to take it back.
    pub undo: Vec<Prior>,
    /// Set when the new day is after an exam or deadline of a stack the items sit in.
    pub warning: Option<String>,
}

/// The warning for putting items of these stacks on `to_day`, if an exam or deadline comes before it.
fn warning_for(
    session: &VaultSession,
    stack: Option<Uid>,
    (to_day, today): (i64, i64),
) -> Result<Option<String>, ServiceError> {
    let conn = &session.conn;
    let stacks: Vec<StackRow> = load_overview(conn).map_err(ServiceError::Store)?.stacks;
    let by_folder = exams(conn, &stacks, today).map_err(ServiceError::Store)?;
    let Some(own) = stacks.iter().find(|s| Some(s.uid) == stack) else {
        return Ok(None);
    };
    let exam = by_folder
        .get(&own.folder)
        .copied()
        .filter(|d| *d >= today && *d < to_day);
    let said: Vec<String> = exam
        .iter()
        .map(|d| format!("{} ({})", own.title, format_date(date_from_days(*d))))
        .collect();
    Ok((!said.is_empty())
        .then(|| format!("That is after the exam or due date of {}.", said.join(", "))))
}

/// Make the items due on `to_day` (the start of that local day) in one stack (`None` for the Inbox) and keep
/// everything else of their schedule there; other stacks' schedules of the same items stay as they are. Items with
/// no schedule in the stack are left out of the count. A move is undone with [`undo_move`].
pub fn move_reviews(
    session: &VaultSession,
    (stack, items): (Option<Uid>, &[Uid]),
    to_day: i64,
    now: UnixMs,
) -> Result<Moved, ServiceError> {
    let due = local_day_start(to_day)
        .0
        .max(now.0.min(local_day_start(to_day).0));
    let key = stack.unwrap_or(Uid(0));
    let mut undo = Vec::new();
    for item in items {
        let before = load_dues_in(&session.conn, (*item, key)).map_err(ServiceError::Store)?;
        if before.fsrs.is_none() && before.sm2.is_none() {
            continue;
        }
        let moved = Dues {
            fsrs: before.fsrs.map(|_| due),
            sm2: before.sm2.map(|_| due),
        };
        set_dues_in(&session.conn, (*item, key), moved).map_err(ServiceError::Store)?;
        undo.push(Prior {
            item: *item,
            stack: key,
            dues: before,
        });
    }
    let warning = warning_for(session, stack, (to_day, local_day_of(now)))?;
    Ok(Moved {
        moved: undo.len(),
        undo,
        warning,
    })
}

/// Put the due dates back as a move found them.
pub fn undo_move(session: &VaultSession, undo: &[Prior]) -> Result<(), ServiceError> {
    for p in undo {
        set_dues_in(&session.conn, (p.item, p.stack), p.dues).map_err(ServiceError::Store)?;
    }
    Ok(())
}
