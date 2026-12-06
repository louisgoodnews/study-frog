//! Persistence of reviews and FSRS memory state.

use std::collections::HashMap;

pub use crate::reviews::{
    TimedReview, insert_review, insert_review_in, insert_review_of, insert_review_timed,
    load_reviews, load_reviews_timed, load_reviews_timed_in, set_latest_review_rating,
};
pub use crate::schedule_primary::{
    load_mem_state, load_sm2_state, primary_stack, save_mem_state, save_sm2_state,
};
use rusqlite::Connection;
use studyfrog_core::memory::{MemState, Sm2State};
use studyfrog_core::scheduler::Scheduler;
use studyfrog_core::time::UnixMs;
use studyfrog_core::uid::Uid;

use crate::error::StoreError;
pub use crate::schedule_mem::{load_all_mem_states, load_mem_state_in, save_mem_state_in};
use crate::schedule_sm2::all_sm2;
pub use crate::schedule_sm2::{load_sm2_state_in, save_sm2_state_in};

/// FSRS state with the times the scheduler needs.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StoredMem {
    /// Stability and difficulty.
    pub state: MemState,
    /// When the item is next due.
    pub due: UnixMs,
    /// When it was last reviewed.
    pub last_review: UnixMs,
}

/// SM-2 state with the times the scheduler needs.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StoredSm2 {
    /// Ease, repetitions and interval.
    pub state: Sm2State,
    /// When the item is next due.
    pub due: UnixMs,
    /// When it was last reviewed.
    pub last_review: UnixMs,
}

/// What the queue builder needs to know about a scheduled item, whatever scheduled it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Scheduled {
    /// FSRS state, when the item has one (used by difficulty filters and orders).
    pub memory: Option<MemState>,
    /// When the item is next due, according to the item's current scheduler.
    pub due: UnixMs,
    /// When it was last reviewed.
    pub last_review: UnixMs,
}

/// Every scheduled item. `scheduler_of` says which algorithm an item uses now; when an item only has
/// state from the other algorithm (its stack was switched), that state's due date keeps it scheduled
/// until its next review creates fresh state in the new algorithm.
pub fn load_schedules(
    conn: &Connection,
    scheduler_of: impl Fn(Uid) -> Scheduler,
) -> Result<HashMap<Uid, Scheduled>, StoreError> {
    let (fsrs, sm2) = (load_all_mem_states(conn)?, all_sm2(conn)?);
    let uids: std::collections::HashSet<Uid> = fsrs.keys().chain(sm2.keys()).copied().collect();
    let pick = |uid: Uid| {
        let (f, s) = (fsrs.get(&uid), sm2.get(&uid));
        let (due, last) = match scheduler_of(uid) {
            Scheduler::Fsrs => f
                .map(|m| (m.due, m.last_review))
                .or(s.map(|m| (m.due, m.last_review))),
            Scheduler::Sm2 => s
                .map(|m| (m.due, m.last_review))
                .or(f.map(|m| (m.due, m.last_review))),
        }?;
        Some(Scheduled {
            memory: f.map(|m| m.state),
            due,
            last_review: last,
        })
    };
    Ok(uids
        .into_iter()
        .filter_map(|uid| pick(uid).map(|s| (uid, s)))
        .collect())
}
