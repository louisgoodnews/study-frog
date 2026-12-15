//! Pure Match Mode serious-game attempt logging and structured debriefing (Increment 1).
//!
//! Complies with Invariant P1: zero inherent impl blocks; all logic lives in pure free functions.

mod attempt;
mod build;
mod confusion;
mod nudge;

pub use attempt::{new_attempt_log, step_with_log};
pub use build::{build_debrief, is_due_or_weak};
pub use nudge::mastery_nudge;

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
