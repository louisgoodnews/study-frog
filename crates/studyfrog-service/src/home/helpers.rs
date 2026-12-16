//! Helpers for the home summary: the most overdue items of the kept stacks and the calendar entries of the coming days.

use std::collections::BTreeSet;

use rusqlite::Connection;
use studyfrog_calendar::recurrence::occurrences_all;
use studyfrog_calendar::session::Session;
use studyfrog_core::civil::{Date, add_days};
use studyfrog_core::time::UnixMs;
use studyfrog_core::uid::Uid;
use studyfrog_store::overview::{IndexedItem, ItemRow, due_items};

use super::types::{UPCOMING_DAYS, Upcoming};
use crate::session::ServiceError;

/// The most overdue items, leaving out those of expired stacks.
pub(super) fn kept_due_items(
    conn: &Connection,
    cutoff: UnixMs,
    kept: &[IndexedItem],
) -> Result<Vec<ItemRow>, ServiceError> {
    let keep: BTreeSet<Uid> = kept.iter().map(|i| i.uid).collect();
    let mut rows = due_items(conn, cutoff.0, 64).map_err(ServiceError::Store)?;
    rows.retain(|r| keep.contains(&r.uid));
    rows.truncate(8);
    Ok(rows)
}

/// The calendar entries of the coming days, from tomorrow to `UPCOMING_DAYS` ahead, in date and time order.
pub(super) fn upcoming(sessions: &[Session], today: Date) -> Vec<Upcoming> {
    let (from, to) = (add_days(today, 1), add_days(today, UPCOMING_DAYS));
    let mut list: Vec<Upcoming> = occurrences_all(sessions, from, to)
        .into_iter()
        .filter_map(|o| {
            let s = sessions.iter().find(|s| s.id == o.session)?;
            Some(Upcoming {
                title: s.title.clone(),
                kind: s.kind,
                date: o.date,
                start_minute: o.start_minute,
            })
        })
        .collect();
    list.sort_by_key(|u| (u.date, u.start_minute));
    list
}
