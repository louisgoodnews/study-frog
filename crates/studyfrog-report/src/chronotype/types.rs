//! The data the chronotype reads and reports: timed reviews and answer times, buckets and windows.

use super::*;

/// A review at a moment, with the local UTC offset then.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TimedReview {
    /// Unix milliseconds.
    pub at_ms: i64,
    /// Local UTC offset in minutes (east positive).
    pub offset_minutes: i32,
    /// The rating.
    pub rating: Rating,
}

/// An answer time at a moment, with the local UTC offset then.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TimedLatency {
    /// Unix milliseconds.
    pub at_ms: i64,
    /// Local UTC offset in minutes.
    pub offset_minutes: i32,
    /// Time to reveal or answer, paused time excluded.
    pub ms: u32,
}

/// The numbers of one hour or weekday.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ClockBucket {
    /// Reviews.
    pub reviews: u32,
    /// Not rated Again.
    pub recalled: u32,
    /// Rated Good or Easy.
    pub good_easy: u32,
    /// Answer times recorded.
    pub answers: u32,
    /// Median answer time.
    pub median_ms: Option<u32>,
    /// 90th percentile of the answer time.
    pub p90_ms: Option<u32>,
}

/// A stretch of consecutive hours (it may wrap past midnight).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ClockWindow {
    /// First local hour.
    pub start_hour: u8,
    /// Hours covered.
    pub hours: u8,
    /// Recall share in the window.
    pub retention: f32,
    /// Median answer time in the window.
    pub median_ms: Option<u32>,
    /// Reviews in the window.
    pub reviews: u32,
}

/// The whole profile.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ChronotypeReport {
    /// 24 local hours, 0 first.
    pub hours: Vec<ClockBucket>,
    /// 7 weekdays, Monday first.
    pub weekdays: Vec<ClockBucket>,
    /// The window where recall is highest for its answer time.
    pub peak: Option<ClockWindow>,
    /// The window where it is lowest (not overlapping the peak).
    pub trough: Option<ClockWindow>,
    /// The weekday with the best recall (index, Monday 0), among those with enough reviews.
    pub best_weekday: Option<usize>,
    /// The weekday with the worst recall.
    pub worst_weekday: Option<usize>,
    /// The minimum reviews per bucket that was used.
    pub min_reviews: u32,
    /// Median of every answer time.
    pub overall_median_ms: Option<u32>,
}
