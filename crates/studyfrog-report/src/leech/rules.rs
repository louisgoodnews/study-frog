//! The thresholds of each signal, and the defaults the story gives.

/// Where each signal starts to count.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LeechRules {
    /// Again ratings after the first review.
    pub min_lapses: u32,
    /// Hard or Again ratings in a row at the end.
    pub min_streak: u32,
    /// Times the group's median time per item.
    pub burden_ratio: f32,
    /// Reviews after which the stability should have grown.
    pub stagnant_reviews: u32,
    /// Stability (days) still under which an item with that many reviews is stuck.
    pub stagnant_stability: f32,
}

/// The defaults of the story: 4 lapses, a streak of 3, 3 times the median time, under 7 days after 6 reviews.
pub fn leech_rules_default() -> LeechRules {
    LeechRules {
        min_lapses: 4,
        min_streak: 3,
        burden_ratio: 3.0,
        stagnant_reviews: 6,
        stagnant_stability: 7.0,
    }
}
