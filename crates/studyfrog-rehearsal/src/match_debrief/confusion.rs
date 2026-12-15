//! Counting confusions between pairs, and how often each pair was involved in them.

use std::collections::BTreeMap;

use super::ConfusionSummary;

/// Count each normalized mismatch pair and sort by count descending, then pair ascending.
pub(super) fn build_confusions(mismatches: &[(usize, usize)]) -> Vec<ConfusionSummary> {
    let mut counts: BTreeMap<(usize, usize), u32> = BTreeMap::new();
    for &(a, b) in mismatches {
        let key = (a.min(b), a.max(b));
        *counts.entry(key).or_insert(0) += 1;
    }
    let mut out: Vec<ConfusionSummary> = counts
        .into_iter()
        .map(|((pair_a, pair_b), count)| ConfusionSummary {
            pair_a,
            pair_b,
            count,
        })
        .collect();
    out.sort_by(|a, b| {
        b.count
            .cmp(&a.count)
            .then_with(|| (a.pair_a, a.pair_b).cmp(&(b.pair_a, b.pair_b)))
    });
    out
}

/// Total number of confusions that involve `pair_id` on either side.
pub(super) fn mismatch_frequency(pair_id: usize, confusions: &[ConfusionSummary]) -> u32 {
    confusions
        .iter()
        .filter(|c| c.pair_a == pair_id || c.pair_b == pair_id)
        .map(|c| c.count)
        .sum()
}
