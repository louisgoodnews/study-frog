//! The plain data the progress analysis quotes: the confidence block, the weak spots, the busy stacks and
//! the metrics that hold them.

use studyfrog_report::calibration_types::CalibrationBias;

/// How well the self-ratings agreed with the measured recall.
#[derive(Debug, Clone, PartialEq)]
pub struct Confidence {
    /// Too sure, too unsure, or about right.
    pub bias: CalibrationBias,
    /// The average self-rating, in percent, when there were any.
    pub self_percent: Option<f32>,
    /// The share of reviews remembered, in percent, when there were any.
    pub measured_percent: Option<f32>,
}

/// An item the user knows least.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WeakSpot {
    /// Its title.
    pub title: String,
    /// How familiar the user is with it, in percent.
    pub familiar_percent: u8,
}

/// A stack with reviews waiting.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BusyStack {
    /// Its title.
    pub title: String,
    /// Items due now.
    pub due: usize,
}

/// Every number the analysis may quote. Empty or `None` means the vault has no such data yet.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ProgressMetrics {
    /// Reviews in the whole history.
    pub reviews_total: usize,
    /// Reviews made today.
    pub reviews_today: u32,
    /// Consecutive days with a review.
    pub streak_days: u32,
    /// Items due now.
    pub due_now: usize,
    /// Items never reviewed.
    pub new_items: usize,
    /// Items in today's run (due plus the new ones the limits allow).
    pub ready_today: usize,
    /// The share of reviews remembered when asked again after a gap, in percent.
    pub recall_percent: Option<f32>,
    /// Reviews expected over the next seven days.
    pub expected_next_week: f32,
    /// Self-rating against measured recall, when there is enough data.
    pub confidence: Option<Confidence>,
    /// Items that keep being forgotten or take far too long, strongest first.
    pub stubborn_total: usize,
    /// The first few of those, by title.
    pub stubborn: Vec<String>,
    /// The items the user knows least.
    pub weak_spots: Vec<WeakSpot>,
    /// The stacks with the most due items.
    pub busy_stacks: Vec<BusyStack>,
}
