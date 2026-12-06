//! Types of a Survival run: items, outcome, session state and debrief.

use studyfrog_core::uid::Uid;

/// Default starting hearts in a Survival run.
pub const DEFAULT_HEARTS: u8 = 3;

/// One item in a Survival run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SurvivalItem {
    /// Vault item identifier.
    pub uid: Uid,
    /// Display title.
    pub title: String,
    /// Prompt or front text.
    pub prompt: String,
    /// Reference answer or back text.
    pub answer: String,
    /// Whether this item is due or weak/unfamiliar (`SG-RISK-03`).
    pub is_due_or_weak: bool,
}

/// Outcome of a Survival run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SurvivalOutcome {
    /// Run is still active.
    Active,
    /// All items cleared with at least one heart remaining.
    Cleared,
    /// All hearts lost.
    OutOfHearts,
}

/// Pure state of a Survival run (`PracticeOnly`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SurvivalSession {
    /// Ordered items in the run.
    pub items: Vec<SurvivalItem>,
    /// Current item index.
    pub index: usize,
    /// Remaining hearts.
    pub hearts: u8,
    /// Current consecutive correct streak.
    pub streak: u32,
    /// Best streak achieved in this run.
    pub best_streak: u32,
    /// Number of items answered correctly.
    pub correct_count: usize,
    /// Whether the current item's answer is revealed.
    pub revealed: bool,
    /// Outcome status.
    pub outcome: SurvivalOutcome,
    /// Missed item UIDs (deduplicated) for post-round targeted drill.
    pub missed_uids: Vec<Uid>,
}

/// Structured post-round debrief (`SG-MECH-04`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SurvivalDebrief {
    /// Accuracy percentage (`0..=100`).
    pub accuracy_pct: u8,
    /// Total items answered.
    pub answered: usize,
    /// Best streak achieved.
    pub best_streak: u32,
    /// Share of items in the round that were due or weak.
    pub due_or_weak_count: usize,
    /// Missed item UIDs ready for 1-click drill.
    pub missed_uids: Vec<Uid>,
    /// Missed item titles paired with `missed_uids`.
    pub missed_titles: Vec<String>,
}
