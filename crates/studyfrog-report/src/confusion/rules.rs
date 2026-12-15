//! When two items count as confused, and the defaults used in the app.

/// When two items count as confused.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PairRules {
    /// Lapse days an item needs to be looked at.
    pub min_lapses: usize,
    /// Days between two lapses that still count as close.
    pub window_days: i64,
    /// Close lapses a pair needs.
    pub min_co_lapses: u32,
    /// Word overlap (Jaccard) that counts as alike.
    pub min_similarity: f32,
    /// At most this many items are compared (those with the most lapses).
    pub max_candidates: usize,
}

/// The defaults: 2 lapses each, within a day of each other, twice; 30 % shared words; 400 items.
pub fn pair_rules_default() -> PairRules {
    PairRules {
        min_lapses: 2,
        window_days: 1,
        min_co_lapses: 2,
        min_similarity: 0.3,
        max_candidates: 400,
    }
}
