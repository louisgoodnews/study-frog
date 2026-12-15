//! The edges of the fatigue buckets, and the thresholds that mark fatigue.

/// Lower edges of the elapsed-time buckets in minutes; the last one is open-ended.
pub const TIME_EDGES_MIN: [u32; 6] = [0, 5, 10, 15, 20, 30];
/// Lower edges of the position buckets; the last one is open-ended.
pub const POSITION_EDGES: [u32; 5] = [1, 11, 21, 36, 51];
/// Reviews a bucket needs before it can be the fatigue point.
pub const MIN_PACE_REVIEWS: u32 = 10;
/// A drop in recall of this many percentage points against the first ten minutes is fatigue.
pub const RECALL_DROP_POINTS: f32 = 8.0;
/// A rise in the median answer time of this share against the first ten minutes is fatigue.
pub const LATENCY_RISE: f32 = 0.35;
