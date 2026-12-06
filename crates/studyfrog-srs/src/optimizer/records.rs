//! Historical review records: the samples the optimizer fits against.

/// Historical review log record used for calibration.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ReviewRecord {
    /// Card stability before the review event.
    pub stability: f32,
    /// Card difficulty before the review event.
    pub difficulty: f32,
    /// Days elapsed since the preceding review.
    pub elapsed_days: f32,
    /// Whether the user successfully recalled the item.
    pub recalled: bool,
}

/// Constructor for [`ReviewRecord`].
pub fn review_record(
    stability: f32,
    difficulty: f32,
    elapsed_days: f32,
    recalled: bool,
) -> ReviewRecord {
    ReviewRecord {
        stability,
        difficulty,
        elapsed_days,
        recalled,
    }
}

/// Build [`ReviewRecord`] from numeric rating (1 = Again, >1 = recalled).
pub fn review_record_from_rating(
    stability: f32,
    difficulty: f32,
    elapsed_days: f32,
    rating: u8,
) -> ReviewRecord {
    ReviewRecord {
        stability,
        difficulty,
        elapsed_days,
        recalled: rating > 1,
    }
}
