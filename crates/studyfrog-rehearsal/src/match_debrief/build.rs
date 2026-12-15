//! Building the mastery-first debrief from a finished round and its attempt log.

use super::attempt::push_unique;
use super::confusion::{build_confusions, mismatch_frequency};
use super::{DebriefPairInfo, MatchAttemptLog, MatchDebrief};
use crate::match_mode::MatchModeSession;

/// Returns `true` when an item is due/overdue or has low/absent familiarity (`< 0.5`).
pub fn is_due_or_weak(is_due: bool, familiarity: Option<f32>) -> bool {
    is_due || familiarity.is_none_or(|f| f < 0.5)
}

/// Count the distinct clean pairs in `log` that are within the round and never touched a mismatch.
fn count_clean_pairs(log: &MatchAttemptLog, total_pairs: usize) -> usize {
    let mut unique = Vec::new();
    for &id in &log.clean_pairs {
        if id < total_pairs && !log.touched_wrong.contains(&id) {
            push_unique(&mut unique, id);
        }
    }
    unique.len()
}

/// Builds a mastery-first [`MatchDebrief`] from the session, attempt log, and round metadata.
pub fn build_debrief(
    session: &MatchModeSession,
    log: &MatchAttemptLog,
    round_meta: &[DebriefPairInfo],
) -> MatchDebrief {
    let total_pairs = session.tiles.len() / 2;
    let confusions = build_confusions(&log.pair_mismatches);

    let mut missed_pair_ids = Vec::new();
    for &id in &log.touched_wrong {
        if id < total_pairs {
            push_unique(&mut missed_pair_ids, id);
        }
    }
    missed_pair_ids.sort_by(|&a, &b| {
        mismatch_frequency(b, &confusions)
            .cmp(&mismatch_frequency(a, &confusions))
            .then_with(|| a.cmp(&b))
    });

    let clean_count = count_clean_pairs(log, total_pairs);
    let first_try_accuracy_pct = if total_pairs == 0 {
        0.0
    } else {
        ((clean_count as f32 / total_pairs as f32) * 100.0).clamp(0.0, 100.0)
    };
    let matched_attempts = log
        .attempts
        .saturating_sub(log.pair_mismatches.len() as u32);
    let attempt_accuracy_pct = if log.attempts == 0 {
        0.0
    } else {
        ((matched_attempts as f32 / log.attempts as f32) * 100.0).clamp(0.0, 100.0)
    };

    let due_or_weak_count = round_meta
        .iter()
        .filter(|meta| is_due_or_weak(meta.is_due, meta.familiarity))
        .count();
    let mastered_only_round = !round_meta.is_empty() && due_or_weak_count == 0;

    MatchDebrief {
        total_pairs,
        clean_count,
        missed_pair_ids,
        first_try_accuracy_pct,
        attempt_accuracy_pct,
        due_or_weak_count,
        mastered_only_round,
        confusions,
    }
}
