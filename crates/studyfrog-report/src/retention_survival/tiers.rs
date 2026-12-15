//! The stability tiers, each with its empty forgetting-curve bins, before any review is counted.

use super::*;

/// The stability tiers, each with empty ratio bins and no counts yet.
pub(super) fn empty_tiers() -> Vec<TierCurve> {
    let upper = |edges: &[f32], i: usize| edges.get(i + 1).copied().unwrap_or(f32::INFINITY);
    (0..TIER_EDGES.len())
        .map(|t| TierCurve {
            from_days: TIER_EDGES[t],
            to_days: upper(&TIER_EDGES, t),
            bins: (0..RATIO_EDGES.len())
                .map(|b| CurveBin {
                    from_ratio: RATIO_EDGES[b],
                    to_ratio: upper(&RATIO_EDGES, b),
                    count: RateCount::default(),
                })
                .collect(),
            total: RateCount::default(),
            rmse: None,
        })
        .collect()
}
