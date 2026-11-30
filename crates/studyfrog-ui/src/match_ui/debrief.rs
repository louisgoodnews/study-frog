//! Match Mode debrief state transitions, stealth attempt tracking, and drill launch helpers.
//!
//! Complies with Invariant P1: zero inherent impl blocks; all logic lives in pure free functions.

use studyfrog_core::uid::Uid;
use studyfrog_rehearsal::match_debrief::{
    DebriefPairInfo, MatchDebrief, build_debrief, is_due_or_weak, new_attempt_log, step_with_log,
};
use studyfrog_rehearsal::match_mode::{MatchOutcome, compute_match_score};

use studyfrog_service::match_run::{MatchPair, MatchRound};

use crate::effect::Effect;
use crate::match_ui::{MatchEffect, MatchUiState};
use crate::state::State;

/// Resets per-round stealth attempt tracking and clears any prior debrief.
pub fn reset_round_tracking(ms: &mut MatchUiState) {
    ms.attempt_log = new_attempt_log();
    ms.debrief = None;
    ms.recorded = false;
}

/// The effect that stores a round once it is complete: once per round, as a practice-only run of mode `match`.
/// `wall_ms` is the wall clock now; the round started `elapsed` earlier.
pub fn record_effect(ms: &mut MatchUiState, wall_ms: i64) -> Option<MatchEffect> {
    if !ms.session.completed || ms.recorded || ms.round_entries.is_empty() {
        return None;
    }
    ms.recorded = true;
    let missed: &[usize] = ms
        .debrief
        .as_ref()
        .map_or(&[], |d| d.missed_pair_ids.as_slice());
    let pairs = ms
        .round_entries
        .iter()
        .enumerate()
        .map(|(pair_id, entry)| MatchPair {
            item: entry.uid,
            first_try: !missed.contains(&pair_id),
        })
        .collect();
    let elapsed_ms = ms.session.elapsed_ms;
    Some(MatchEffect::RecordRound {
        round: MatchRound { pairs, elapsed_ms },
        started_ms: wall_ms - i64::from(elapsed_ms),
    })
}

/// Synchronizes legacy `ms.pool` from `ms.entry_pool` for controls and test compatibility.
pub fn sync_legacy_pool(ms: &mut MatchUiState) {
    ms.pool = ms
        .entry_pool
        .iter()
        .map(|entry| (entry.prompt.clone(), entry.answer.clone()))
        .collect();
}

/// Synchronizes legacy `ms.pairs_source` from `ms.round_entries` for grid and restart compatibility.
pub fn sync_legacy_pairs_source(ms: &mut MatchUiState) {
    ms.pairs_source = ms
        .round_entries
        .iter()
        .map(|entry| (entry.prompt.clone(), entry.answer.clone()))
        .collect();
}

/// Builds a [`MatchDebrief`] from the active Match UI state and round entries.
pub fn build_round_debrief(ms: &MatchUiState) -> MatchDebrief {
    let round_meta: Vec<DebriefPairInfo> = ms
        .round_entries
        .iter()
        .enumerate()
        .map(|(pair_id, entry)| DebriefPairInfo {
            pair_id,
            prompt: entry.prompt.clone(),
            answer: entry.answer.clone(),
            is_due: entry.is_due,
            familiarity: entry.familiarity,
        })
        .collect();
    build_debrief(&ms.session, &ms.attempt_log, &round_meta)
}

/// Handles user click on a tile, logging attempts and building debrief on completion.
pub fn handle_select_tile(state: &mut MatchUiState, tile_idx: usize, now_ms: u32) {
    if let MatchOutcome::Completed { .. } =
        step_with_log(&mut state.session, &mut state.attempt_log, tile_idx, now_ms)
    {
        let score = compute_match_score(&state.session);
        state.high_score = state.high_score.max(score);
        state.debrief = Some(build_round_debrief(state));
    }
}

/// Returns `true` when the loaded vault entry pool contains at least one due or weak item.
pub fn has_due_or_weak_in_pool(ms: &MatchUiState) -> bool {
    ms.entry_pool
        .iter()
        .any(|entry| is_due_or_weak(entry.is_due, entry.familiarity))
}

/// Collects deduplicated vault [`Uid`] values for all missed pairs in the completed round.
pub fn missed_drill_uids(ms: &MatchUiState) -> Vec<Uid> {
    let Some(debrief) = &ms.debrief else {
        return Vec::new();
    };
    let mut uids = Vec::new();
    for &pair_id in &debrief.missed_pair_ids {
        let Some(entry) = ms.round_entries.get(pair_id) else {
            continue;
        };
        if !uids.contains(&entry.uid) {
            uids.push(entry.uid);
        }
    }
    uids
}

/// Launches a practice-only active recall drill over the missed items from the completed round.
pub fn drill_missed(state: State) -> (State, Vec<Effect>) {
    let Some(ms) = state.match_state.as_deref() else {
        return (state, Vec::new());
    };
    let uids = missed_drill_uids(ms);
    if uids.is_empty() || state.vault.is_none() {
        return (state, Vec::new());
    }
    crate::reports::drill(state, uids)
}
