//! What the pacer is asked, and the plan it returns.

use super::*;

/// What the pacer is asked.
#[derive(Debug, Clone, PartialEq)]
pub struct PacerInput {
    /// Today.
    pub today: i64,
    /// The exam or due day.
    pub exam_day: i64,
    /// Recall each card should have on the exam day.
    pub target: f32,
    /// Last days kept for consolidation, without new cards.
    pub buffer_days: u32,
    /// How the learner rates.
    pub mix: RatingMix,
    /// The stack's pace.
    pub pace: Pace,
    /// Starts the random sequence.
    pub seed: u64,
}

/// The plan.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExamPace {
    /// Days until the exam.
    pub days_left: i64,
    /// Days new cards can still be started.
    pub study_days: i64,
    /// Cards never seen.
    pub unseen_items: usize,
    /// Seen cards that would be under the target on the exam day without another review.
    pub volatile_items: usize,
    /// New cards to start each study day.
    pub required_new_per_day: u32,
    /// Reviews per day on average, consolidation included.
    pub reviews_per_day: f32,
    /// Minutes per day on average.
    pub minutes_per_day: f32,
    /// Reviews in the last days to lift cards over the target.
    pub consolidation_reviews: f32,
    /// Share of cards at or over the target on the exam day if the plan is kept.
    pub ready_share: f32,
    /// Whether the plan reaches [`READY_SHARE`].
    pub on_track: bool,
}
