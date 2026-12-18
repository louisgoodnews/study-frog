//! Logging the outcomes of the opt-in format comparison from the run engine (STORY-0260). Called inside the
//! transaction that saves a rating, after the rating has updated the schedule.
//!
//! The first rating of an item in a deck is its first try: it logs the format the item was presented in, whether
//! it was right (not "again"), the time to the first response when the run measured it, and the due date the
//! scheduler set after it. The delayed recall is the first scheduled rating, in a later run, at or after that due
//! date. Time to the first response is logged for both, when the run measured it. Nothing else is logged, so a deck's
//! outcomes are one first try and at most one delayed recall per item.

use rusqlite::Connection;
use studyfrog_core::review::Rating;
use studyfrog_core::scheduler::Scheduler;
use studyfrog_core::settings::VaultSettings;
use studyfrog_core::time::UnixMs;
use studyfrog_core::uid::Uid;
use studyfrog_store::error::StoreError;
use studyfrog_store::format_compare::{OutcomeKind, OutcomeRow, insert_outcome_row};
use studyfrog_store::format_fit_presented::presented_fit;
use studyfrog_store::format_run::{first_try_of, has_delayed, run_format_of};
use studyfrog_store::schedule::{load_mem_state_in, load_sm2_state_in};
use studyfrog_store::stack_scope::stack_home;

use crate::rating_timing::RatingTiming;
use crate::settings::scheduler_for;

/// The due date the scheduler now holds for `item` in `stack`, if it has one there.
fn due_in(
    conn: &Connection,
    item: Uid,
    stack: Uid,
    vault: &VaultSettings,
) -> Result<Option<UnixMs>, StoreError> {
    let home = stack_home(conn, stack)?;
    Ok(match scheduler_for(vault, home.as_ref()) {
        Scheduler::Fsrs => load_mem_state_in(conn, (item, stack))?.map(|m| m.due),
        Scheduler::Sm2 => load_sm2_state_in(conn, (item, stack))?.map(|s| s.due),
    })
}

/// Log one rating of `item` in `run`, if the run compares the item. `scheduled` is true when the run updates the
/// schedule; only a scheduled rating can be a delayed recall.
#[allow(clippy::too_many_arguments)]
pub fn log_rating(
    conn: &Connection,
    run: Uid,
    item: Uid,
    rating: Rating,
    timing: Option<RatingTiming>,
    scheduled: bool,
    now: UnixMs,
    vault: &VaultSettings,
) -> Result<(), StoreError> {
    let Some((folder, stack, format)) = run_format_of(conn, run, item)? else {
        return Ok(());
    };
    let correct = rating != Rating::Again;
    let item_format = presented_fit(conn, run, item)?;
    let Some(first) = first_try_of(conn, &folder, item)? else {
        let due_ms = if scheduled {
            due_in(conn, item, stack, vault)?.map(|d| d.0)
        } else {
            None
        };
        return insert_outcome_row(
            conn,
            &OutcomeRow {
                folder: &folder,
                item,
                format,
                correct,
                kind: OutcomeKind::FirstTry,
                run: Some(run),
                latency_ms: timing.map(|t| t.latency_ms),
                due_ms,
                item_format,
                now_ms: now.0,
            },
        );
    };
    let due_reached = first.due_ms.is_some_and(|due| now.0 >= due);
    let later_run = first.run != Some(run);
    if scheduled && later_run && due_reached && !has_delayed(conn, &folder, item)? {
        insert_outcome_row(
            conn,
            &OutcomeRow {
                folder: &folder,
                item,
                format,
                correct,
                kind: OutcomeKind::Delayed,
                run: Some(run),
                latency_ms: timing.map(|t| t.latency_ms),
                due_ms: None,
                item_format,
                now_ms: now.0,
            },
        )?;
    }
    Ok(())
}
