//! Latency percentiles and the histogram bins.
#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure

use super::*;

#[test]
fn percentiles_use_the_nearest_rank_and_the_histogram_bins_every_sample() {
    let mut ms: Vec<u32> = (1..=100).map(|i| i * 100).collect(); // 100 ms ... 10 s
    let s = latency_stats(&mut ms).unwrap();
    assert_eq!(
        (s.n, s.p50, s.p90, s.p95, s.max),
        (100, 5_000, 9_000, 9_500, 10_000)
    );
    assert_eq!(percentile(&[7], 95), Some(7));
    assert_eq!(percentile(&[], 50), None);
    assert_eq!(latency_stats(&mut []), None);
    let bins = histogram(&ms);
    assert_eq!(bins.len(), 9);
    assert_eq!(bins.iter().sum::<u32>(), 100);
    assert_eq!(bins[0], 9, "under one second: 100 ms to 900 ms");
}
