//! Constants of the chronotype: the bucket threshold, the window length and the time units.

/// Reviews a bucket needs by default before it can be part of a peak or trough.
pub const MIN_BUCKET_REVIEWS: u32 = 20;
/// Hours in a peak or trough window.
pub const WINDOW_HOURS: usize = 2;

/// Milliseconds in an hour.
pub(super) const MS_PER_HOUR: i64 = 3_600_000;
/// Milliseconds in a day.
pub(super) const MS_PER_DAY: i64 = 86_400_000;
