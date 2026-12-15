//! The data of calibration: the bias kinds, the diary and review points, and the buckets and report.

use super::*;

/// Systematic cognitive bias observed between self-ratings and objective performance.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CalibrationBias {
    /// Subjective ratings align closely with measured recall (gap within +/- 0.05).
    WellCalibrated,
    /// Subjective ratings exceed measured recall (gap > +0.05).
    Overconfident,
    /// Subjective ratings are lower than measured recall (gap < -0.05).
    Underconfident,
}

/// A diary entry's date and ratings reduced to what calibration needs.
#[derive(Debug, Clone, PartialEq)]
pub struct DiaryRatingPoint {
    /// Civil date of the entry.
    pub date: Date,
    /// Self-assessment ratings.
    pub ratings: BTreeMap<String, RatingValue>,
}

/// A review event with its date, rating, optional item familiarity, and reading timing.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CalibrationReview {
    /// Civil date of the review.
    pub date: Date,
    /// SRS rating given (Again, Hard, Good, Easy).
    pub rating: Rating,
    /// Item familiarity at the time of review, if known.
    pub familiarity: Option<f32>,
    /// Item difficulty rating (1.0..=10.0), if known.
    pub difficulty: Option<f32>,
    /// Milliseconds on the answer side before rating, if recorded.
    pub answer_ms: Option<u32>,
    /// Expected reading time in milliseconds, if recorded.
    pub expected_ms: Option<u32>,
}

/// A time-series bucket comparing subjective and objective metrics on a given date.
#[derive(Debug, Clone, PartialEq)]
pub struct CalibrationBucket {
    /// Date of the bucket.
    pub date: Date,
    /// Number of diary entries for this date.
    pub entries: usize,
    /// Number of reviews completed on this date.
    pub reviews: usize,
    /// Mean self-rated score (0.0 ..= 1.0), or None if no ratings.
    pub self_score: Option<f32>,
    /// Measured accuracy (% recalled without Again, 0.0 ..= 1.0).
    pub accuracy: Option<f32>,
    /// Average item familiarity on this date (0.0 ..= 1.0), if known.
    pub familiarity: Option<f32>,
    /// Subjective score minus objective accuracy (self_score - accuracy), if both exist.
    pub gap: Option<f32>,
}

/// Overall calibration report summarizing self-assessment against measured results.
#[derive(Debug, Clone, PartialEq)]
pub struct CalibrationReport {
    /// Total number of diary entries used in this report.
    pub entries_used: usize,
    /// Total number of reviews evaluated.
    pub reviews_evaluated: usize,
    /// Average self-rated score across evaluated entries (0.0 ..= 1.0).
    pub mean_self_score: Option<f32>,
    /// Overall review accuracy (% recalled without Again, 0.0 ..= 1.0).
    pub mean_accuracy: Option<f32>,
    /// Average item familiarity across reviews (0.0 ..= 1.0).
    pub mean_familiarity: Option<f32>,
    /// Calibration delta (subjective - objective gap).
    pub delta: Option<f32>,
    /// Calibration score: alignment measure (1.0 - mean absolute error, clamped 0.0 ..= 1.0).
    pub score: Option<f32>,
    /// Direction and type of cognitive bias.
    pub bias: CalibrationBias,
    /// Daily buckets ordered chronologically.
    pub buckets: Vec<CalibrationBucket>,
}
