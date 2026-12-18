//! Vault pair/entry loading and round dealing helpers for Match Mode UI (Increment 1).
//!
//! Complies with Invariant P1: zero inherent impl blocks; all logic lives in pure free functions.

use studyfrog_rehearsal::match_mode::match_session_new;
use studyfrog_service::match_entries::{MatchPairEntry, sample_match_entry_round};
use studyfrog_service::match_pairs::{MatchFilter, sample_match_round};

use crate::match_ui::{MatchUiState, debrief, empty_match_ui};
use crate::state::State;

/// Deals a new round from the pool of pairs or entries, seeded so that each round differs, and starts a fresh session for it.
pub(crate) fn deal_from_pool(ms: &mut MatchUiState, now_ms: u32, seed: u64) {
    debrief::reset_round_tracking(ms);
    ms.round_seq = ms.round_seq.wrapping_add(1);
    let mixed = seed ^ ms.round_seq.wrapping_mul(0x9e37_79b9_7f4a_7c15);
    if !ms.entry_pool.is_empty() {
        if ms.entry_pool.len() < 2 {
            ms.round_entries.clear();
            ms.pairs_source.clear();
            ms.session = match_session_new(&[], now_ms, mixed);
            return;
        }
        ms.round_entries =
            sample_match_entry_round(&ms.entry_pool, ms.pair_count, mixed, ms.filter);
        debrief::sync_legacy_pairs_source(ms);
        ms.session = match_session_new(&ms.pairs_source, now_ms, mixed ^ 0x517c_c1b7_2722_0a95);
        return;
    }
    ms.round_entries.clear();
    if ms.pool.len() < 2 {
        ms.pairs_source.clear();
        ms.session = match_session_new(&[], now_ms, mixed);
        return;
    }
    let round = sample_match_round(&ms.pool, ms.pair_count, mixed, ms.filter);
    ms.session = match_session_new(&round, now_ms, mixed ^ 0x517c_c1b7_2722_0a95);
    ms.pairs_source = round;
}

/// Applies a loaded pair pool: on success it stores the pool and deals a round, on failure it clears the round and records the error.
pub(crate) fn apply_pairs_loaded(
    state: &mut State,
    res: Result<Vec<(String, String)>, String>,
    now_ms: u32,
    seed: u64,
) {
    let ms = state
        .match_state
        .get_or_insert_with(|| Box::new(empty_match_ui(None, MatchFilter::All, false)));
    ms.loading = false;
    ms.entry_pool.clear();
    ms.round_entries.clear();
    match res {
        Ok(pool) => {
            ms.error = None;
            ms.pool = pool;
            deal_from_pool(ms, now_ms, seed);
        }
        Err(e) => {
            ms.pool.clear();
            ms.pairs_source.clear();
            debrief::reset_round_tracking(ms);
            ms.session = match_session_new(&[], now_ms, seed);
            ms.error = Some(e);
        }
    }
}

/// Applies loaded match entries: on success it stores them and deals a round, on failure it clears the round and records the error.
pub(crate) fn apply_entries_loaded(
    state: &mut State,
    res: Result<Vec<MatchPairEntry>, String>,
    now_ms: u32,
    seed: u64,
) {
    let ms = state
        .match_state
        .get_or_insert_with(|| Box::new(empty_match_ui(None, MatchFilter::DueFirst, false)));
    ms.loading = false;
    match res {
        Ok(entries) => {
            ms.error = None;
            ms.entry_pool = entries;
            debrief::sync_legacy_pool(ms);
            deal_from_pool(ms, now_ms, seed);
        }
        Err(e) => {
            ms.entry_pool.clear();
            ms.round_entries.clear();
            ms.pool.clear();
            ms.pairs_source.clear();
            debrief::reset_round_tracking(ms);
            ms.session = match_session_new(&[], now_ms, seed);
            ms.error = Some(e);
        }
    }
}
