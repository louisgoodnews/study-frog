//! The bio summary, one review observation, and the correlation of recall with bio events.

/// Rolling 24-hour and most-recent summary of logged bio events.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct BioSummary {
    /// Timestamp of most recent `Eat` event, if any.
    pub last_eat_ms: Option<i64>,
    /// Timestamp of most recent `Drink` event, if any.
    pub last_drink_ms: Option<i64>,
    /// Timestamp of most recent `Sleep` event, if any.
    pub last_sleep_ms: Option<i64>,
    /// Duration (minutes) of the most recent `Sleep` window (`end_ms - at_ms`), if recorded.
    pub last_sleep_minutes: Option<u32>,
    /// Number of meals/snacks logged in the last 24 hours.
    pub eat_count_24h: usize,
    /// Number of drinks logged in the last 24 hours.
    pub drink_count_24h: usize,
    /// Total sleep minutes logged in the last 24 hours.
    pub sleep_minutes_24h: u32,
    /// Total bio events inspected.
    pub total_events: usize,
}

/// One review observation for bio correlation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BioReviewPoint {
    /// Review timestamp in milliseconds.
    pub at_ms: i64,
    /// Whether recall succeeded (`Hard`/`Good`/`Easy`).
    pub recalled: bool,
    /// Answer latency in milliseconds.
    pub latency_ms: u64,
}

/// Accuracy comparison split by recent hydration and meal timing.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct BioCorrelation {
    /// Recall accuracy (`0.0..=1.0`) within 3h after a `Drink` event.
    pub hydrated_accuracy: Option<f64>,
    /// Recall accuracy (`0.0..=1.0`) when no `Drink` was logged in the preceding 3h.
    pub dehydrated_accuracy: Option<f64>,
    /// Recall accuracy (`0.0..=1.0`) within 5h after an `Eat` event.
    pub fed_accuracy: Option<f64>,
    /// Recall accuracy (`0.0..=1.0`) when no `Eat` was logged in the preceding 5h.
    pub unfed_accuracy: Option<f64>,
    /// Sample count in `hydrated` bucket.
    pub hydrated_count: usize,
    /// Sample count in `dehydrated` bucket.
    pub dehydrated_count: usize,
    /// Sample count in `fed` bucket.
    pub fed_count: usize,
    /// Sample count in `unfed` bucket.
    pub unfed_count: usize,
}
