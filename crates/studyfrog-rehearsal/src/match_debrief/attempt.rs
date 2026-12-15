//! Logging each Match Mode selection into an attempt log while the session advances.

use crate::match_mode::{MatchModeSession, MatchOutcome, select_tile};

use super::MatchAttemptLog;

/// Creates a fresh, empty [`MatchAttemptLog`] for a Match Mode round.
pub fn new_attempt_log() -> MatchAttemptLog {
    MatchAttemptLog::default()
}

/// Add `id` to `list` unless it is already there.
pub(super) fn push_unique(list: &mut Vec<usize>, id: usize) {
    if !list.contains(&id) {
        list.push(id);
    }
}

/// Log a clean first-try match of `pair_id`, unless the pair was already involved in a mismatch.
fn record_clean_pair(log: &mut MatchAttemptLog, pair_id: usize) {
    log.attempts = log.attempts.saturating_add(1);
    if !log.touched_wrong.contains(&pair_id) {
        push_unique(&mut log.clean_pairs, pair_id);
    }
}

/// Log a mismatch between tiles of pairs `a` and `b`, keeping the pair order normalized.
fn record_mismatch(log: &mut MatchAttemptLog, a: usize, b: usize) {
    log.attempts = log.attempts.saturating_add(1);
    log.pair_mismatches.push((a.min(b), a.max(b)));
    push_unique(&mut log.touched_wrong, a);
    push_unique(&mut log.touched_wrong, b);
}

/// Advances `session` via [`select_tile`] while stealthily logging outcomes into `log`.
pub fn step_with_log(
    session: &mut MatchModeSession,
    log: &mut MatchAttemptLog,
    tile_idx: usize,
    current_t_ms: u32,
) -> MatchOutcome {
    let first_pair = session
        .selected_first
        .and_then(|idx| session.tiles.get(idx))
        .map(|tile| tile.pair_id);
    let second_pair = session.tiles.get(tile_idx).map(|tile| tile.pair_id);

    let outcome = select_tile(session, tile_idx, current_t_ms);
    match outcome {
        MatchOutcome::Matched { pair_id, .. } => record_clean_pair(log, pair_id),
        MatchOutcome::Completed { .. } => {
            if let Some(pair_id) = second_pair {
                record_clean_pair(log, pair_id);
            }
        }
        MatchOutcome::Mismatch { .. } => {
            if let (Some(a), Some(b)) = (first_pair, second_pair) {
                record_mismatch(log, a, b);
            }
        }
        MatchOutcome::Selected(_) | MatchOutcome::Deselected | MatchOutcome::Ignored => {}
    }
    outcome
}
