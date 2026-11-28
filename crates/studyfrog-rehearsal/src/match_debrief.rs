//! Pure Match Mode serious-game attempt logging and structured debriefing (Increment 1).
//!
//! Complies with Invariant P1: zero inherent impl blocks; all logic lives in pure free functions.

use std::collections::BTreeMap;

use crate::match_mode::{MatchModeSession, MatchOutcome, select_tile};

/// Per-pair metadata carried from vault items into Match Mode debriefing.
#[derive(Debug, Clone, PartialEq)]
pub struct DebriefPairInfo {
    /// Zero-based pair identifier matching `MatchTile::pair_id`.
    pub pair_id: usize,
    /// Prompt/front text shown on the prompt tile.
    pub prompt: String,
    /// Answer/back text shown on the answer tile.
    pub answer: String,
    /// Whether the underlying vault item was due or overdue at round start.
    pub is_due: bool,
    /// Current familiarity score in `0.0..=1.0`, or `None` if unstudied.
    pub familiarity: Option<f32>,
}

/// Stealth attempt and confusion log accumulated during a Match Mode round.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MatchAttemptLog {
    /// Total pair-resolution attempts (matched + mismatched).
    pub attempts: u32,
    /// Pair IDs matched cleanly on the first attempt without prior mismatch involvement.
    pub clean_pairs: Vec<usize>,
    /// Normalized `(min_pair, max_pair)` mismatch pairs in chronological order.
    pub pair_mismatches: Vec<(usize, usize)>,
    /// Unique pair IDs involved in at least one mismatch during the round.
    pub touched_wrong: Vec<usize>,
}

/// Aggregated confusion count between two distinct pairs in a Match round.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConfusionSummary {
    /// Lower pair ID of the confused pair (`pair_a <= pair_b`).
    pub pair_a: usize,
    /// Higher pair ID of the confused pair.
    pub pair_b: usize,
    /// Number of times these two pairs were mismatched together.
    pub count: u32,
}

/// Mastery-first structured summary of a completed Match Mode round.
#[derive(Debug, Clone, PartialEq)]
pub struct MatchDebrief {
    /// Total number of pairs in the round.
    pub total_pairs: usize,
    /// Number of pairs matched cleanly on the first try.
    pub clean_count: usize,
    /// Missed pair IDs sorted by mismatch frequency descending, then `pair_id` ascending.
    pub missed_pair_ids: Vec<usize>,
    /// Percentage of pairs matched on the first try (`0.0..=100.0`).
    pub first_try_accuracy_pct: f32,
    /// Percentage of attempts that resulted in a match (`0.0..=100.0`).
    pub attempt_accuracy_pct: f32,
    /// Count of round pairs whose underlying item is due or low-familiarity (`< 0.5` or `None`).
    pub due_or_weak_count: usize,
    /// `true` when `round_meta` is non-empty and all pairs were non-due with familiarity `>= 0.5`.
    pub mastered_only_round: bool,
    /// Normalized pair confusions sorted by count descending, then `(pair_a, pair_b)` ascending.
    pub confusions: Vec<ConfusionSummary>,
}

/// Creates a fresh, empty [`MatchAttemptLog`] for a Match Mode round.
pub fn new_attempt_log() -> MatchAttemptLog {
    MatchAttemptLog::default()
}

/// Returns `true` when an item is due/overdue or has low/absent familiarity (`< 0.5`).
pub fn is_due_or_weak(is_due: bool, familiarity: Option<f32>) -> bool {
    is_due || familiarity.is_none_or(|f| f < 0.5)
}

fn push_unique(list: &mut Vec<usize>, id: usize) {
    if !list.contains(&id) {
        list.push(id);
    }
}

fn record_clean_pair(log: &mut MatchAttemptLog, pair_id: usize) {
    log.attempts = log.attempts.saturating_add(1);
    if !log.touched_wrong.contains(&pair_id) {
        push_unique(&mut log.clean_pairs, pair_id);
    }
}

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

fn build_confusions(mismatches: &[(usize, usize)]) -> Vec<ConfusionSummary> {
    let mut counts: BTreeMap<(usize, usize), u32> = BTreeMap::new();
    for &(a, b) in mismatches {
        let key = (a.min(b), a.max(b));
        *counts.entry(key).or_insert(0) += 1;
    }
    let mut out: Vec<ConfusionSummary> = counts
        .into_iter()
        .map(|((pair_a, pair_b), count)| ConfusionSummary {
            pair_a,
            pair_b,
            count,
        })
        .collect();
    out.sort_by(|a, b| {
        b.count
            .cmp(&a.count)
            .then_with(|| (a.pair_a, a.pair_b).cmp(&(b.pair_a, b.pair_b)))
    });
    out
}

fn mismatch_frequency(pair_id: usize, confusions: &[ConfusionSummary]) -> u32 {
    confusions
        .iter()
        .filter(|c| c.pair_a == pair_id || c.pair_b == pair_id)
        .map(|c| c.count)
        .sum()
}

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

/// Returns an informational guidance nudge for anti-farming or targeted remediation.
pub fn mastery_nudge(
    debrief: &MatchDebrief,
    has_due_or_weak_in_pool: bool,
) -> Option<&'static str> {
    if debrief.mastered_only_round && has_due_or_weak_in_pool {
        return Some(
            "This round covered mastered items only; switch to Due first to reinforce due or low-familiarity items.",
        );
    }
    if !debrief.missed_pair_ids.is_empty() {
        return Some("Drill the missed items below in active recall to build durable retention.");
    }
    None
}
