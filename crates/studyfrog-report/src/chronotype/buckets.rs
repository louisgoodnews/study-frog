//! Counting reviews and answer times into a bucket, and reading a bucket's recall.

use super::*;

/// Counts one review into a bucket.
pub(super) fn add_review(b: &mut ClockBucket, rating: Rating) {
    b.reviews += 1;
    b.recalled += u32::from(rating != Rating::Again);
    b.good_easy += u32::from(matches!(rating, Rating::Good | Rating::Easy));
}

/// Sorts the answer times and records the bucket's answer count and percentiles.
pub(super) fn finish(b: &mut ClockBucket, ms: &mut [u32]) {
    ms.sort_unstable();
    b.answers = ms.len() as u32;
    (b.median_ms, b.p90_ms) = (percentile(ms, 50), percentile(ms, 90));
}

/// Share of reviews recalled; a bucket with no reviews counts as one, so it never divides by zero.
pub(super) fn rate(reviews: u32, recalled: u32) -> f32 {
    recalled as f32 / reviews.max(1) as f32
}

/// Recall for the time it takes: `retention / ln(median_ms)` (higher is better).
pub(super) fn score(w: &ClockWindow, fallback_ms: u32) -> f32 {
    let ms = w.median_ms.unwrap_or(fallback_ms).max(2) as f32;
    w.retention / ms.ln()
}
