//! The live check for a spike in the answer time within one run.

use super::*;

/// How many times slower than usual `latest` is, when it is a spike: at least five earlier answers in
/// this run, at least twice their median and at least five seconds more. `None` otherwise.
pub fn latency_spike(earlier: &[u32], latest: u32) -> Option<f32> {
    if earlier.len() < 5 {
        return None;
    }
    let mut sorted = earlier.to_vec();
    sorted.sort_unstable();
    let median = percentile(&sorted, 50)?.max(1);
    (latest >= median * 2 && latest - median >= 5_000).then(|| latest as f32 / median as f32)
}
