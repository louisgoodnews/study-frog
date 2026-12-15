//! One review as the survival analysis reads it.

use super::*;

/// One review of an item, in the order they happened.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SurvivalReview {
    /// The item, as a number.
    pub item: u64,
    /// The rating.
    pub rating: Rating,
    /// Days since the item's previous review (0 for the first).
    pub elapsed_days: f32,
}
