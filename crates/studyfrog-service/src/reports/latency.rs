//! Answer latency per difficulty mark: the percentiles for each mark that has samples.

use studyfrog_core::event::Difficulty;
use studyfrog_report::latency::latency_stats;

use super::types::MarkLatency;

/// The latency percentiles for each difficulty mark, and for items with no mark, that have samples.
pub(super) fn latency_by_mark(
    samples: &[studyfrog_report::latency::FlipSample],
) -> Vec<MarkLatency> {
    [
        None,
        Some(Difficulty::Easy),
        Some(Difficulty::Medium),
        Some(Difficulty::Difficult),
    ]
    .into_iter()
    .filter_map(|mark| {
        let mut ms: Vec<u32> = samples
            .iter()
            .filter(|s| s.mark == mark)
            .map(|s| s.ms)
            .collect();
        latency_stats(&mut ms).map(|stats| MarkLatency { mark, stats })
    })
    .collect()
}
