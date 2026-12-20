//! Writes one rating into one stack, with that stack's own scheduler, retention and history.

use rusqlite::Connection;
use studyfrog_core::review::Rating;
use studyfrog_core::scheduler::Scheduler;
use studyfrog_core::settings::VaultSettings;
use studyfrog_core::time::UnixMs;
use studyfrog_core::uid::Uid;
use studyfrog_store::error::StoreError;
use studyfrog_store::schedule::{
    insert_review_of, load_mem_state_in, load_sm2_state_in, save_mem_state_in, save_sm2_state_in,
};
use studyfrog_store::stack_scope::stack_home;

use crate::familiarity::{retime_fsrs, retime_sm2};
use crate::rating_timing::RatingTiming;
use crate::schedule::{apply_rating_calibrated, apply_rating_sm2, observed_difficulties};
use crate::settings::{params_for, scheduler_for};

/// Writes one rating as a review and a new memory state in one stack, and returns the review row id.
pub(super) fn rate_in_stack(
    conn: &Connection,
    (item, stack, first): (Uid, Uid, Option<i64>),
    (rating, timing, hinted): (Rating, Option<RatingTiming>, bool),
    now: UnixMs,
    vault: &VaultSettings,
) -> Result<i64, StoreError> {
    let key = (item, stack);
    let home = stack_home(conn, stack)?;
    let timed = timing.map(|t| (t.answer_ms, t.expected_ms));
    let given = (item, rating, timing, hinted);
    match scheduler_for(vault, home.as_ref()) {
        Scheduler::Fsrs => {
            let params = params_for(vault, home.and_then(|h| h.request_retention));
            let prev = load_mem_state_in(conn, key)?;
            let observed = if prev.is_none() && vault.calibrated_start {
                observed_difficulties(conn)?
            } else {
                Vec::new()
            };
            let (review, mut mem) =
                apply_rating_calibrated(prev.as_ref(), item, rating, now, &params, &observed);
            retime_fsrs(conn, &mut mem, given, (&params, vault, home.as_ref()))?;
            let id = insert_review_of(conn, &review, (stack, first), timed, hinted)?;
            save_mem_state_in(conn, key, &mem).map(|()| id)
        }
        Scheduler::Sm2 => {
            let prev = load_sm2_state_in(conn, key)?;
            let max = vault.maximum_interval_days;
            let (review, mut state) = apply_rating_sm2(prev.as_ref(), item, rating, now, max);
            retime_sm2(conn, &mut state, given, (vault, home.as_ref()))?;
            let id = insert_review_of(conn, &review, (stack, first), timed, hinted)?;
            save_sm2_state_in(conn, key, &state).map(|()| id)
        }
    }
}
