//! The inputs and outputs of the leech search: an item's history, the reasons, and a flagged item.

use super::*;

/// What is known about one scheduled item.
#[derive(Debug, Clone, PartialEq)]
pub struct LeechInput {
    /// The item, as a number.
    pub item: u64,
    /// Its group (stack): time burden is measured against the group's median.
    pub group: u32,
    /// Its ratings, oldest first.
    pub ratings: Vec<Rating>,
    /// Time spent on it in runs, in milliseconds (showing to rating).
    pub total_ms: u64,
    /// Its FSRS stability now, in days.
    pub stability: Option<f32>,
}

/// Why an item is a leech.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LeechReason {
    /// Forgotten again and again.
    RepeatedLapses,
    /// Hard or Again several times in a row lately.
    StruggleStreak,
    /// Takes far longer than the other items of its stack.
    HighLatencyBurden,
    /// Many reviews and still a short stability.
    StagnantStability,
}

/// A flagged item.
#[derive(Debug, Clone, PartialEq)]
pub struct LeechItem {
    /// The item.
    pub item: u64,
    /// Its group.
    pub group: u32,
    /// Again ratings after the first review.
    pub lapses: u32,
    /// Hard or Again in a row at the end.
    pub streak: u32,
    /// Ratings.
    pub reviews: u32,
    /// Its time over the group's median time per item.
    pub time_burden: Option<f32>,
    /// Stability per review, in days.
    pub efficiency: Option<f32>,
    /// Every reason that applies, the strongest first.
    pub reasons: Vec<LeechReason>,
    /// How strongly it is a leech (the sum of each signal over its threshold).
    pub score: f32,
}
