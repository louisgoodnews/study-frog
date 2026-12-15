//! Counting one sample into a bucket, and the bucket's answer-time percentiles.

use super::*;

/// Counts one rated sample into a bucket.
pub(super) fn add(b: &mut PaceBucket, s: &SessionSample) {
    b.reviews += 1;
    b.recalled += u32::from(s.rating != Rating::Again);
    b.good_easy += u32::from(matches!(s.rating, Rating::Good | Rating::Easy));
}

/// Sorts the answer times and records the bucket's median and 90th percentile.
pub(super) fn percentiles(b: &mut PaceBucket, ms: &mut [u32]) {
    ms.sort_unstable();
    (b.median_ms, b.p90_ms) = (percentile(ms, 50), percentile(ms, 90));
}

/// Whole minutes of active time in a sample.
pub(super) fn minutes(s: &SessionSample) -> u32 {
    s.active_ms / 60_000
}
