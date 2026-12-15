//! Counting one review by maturity, timing, stability tier and ratio bin.

use super::*;

/// Counts one review into the report's maturity, timing, tier and bin counts.
pub(super) fn count(
    report: &mut SurvivalReport,
    prev: &MemState,
    rating: Rating,
    t: f32,
    p: &Params,
) {
    let s = prev.stability.max(0.001);
    let (recalled, predicted) = (rating != Rating::Again, retrievability(prev, t, p));
    let (ratio_s, ratio_i) = (t / s, t / interval_exact(prev, p).max(1.0));
    let mature = s >= MATURE_DAYS;
    add(
        if mature {
            &mut report.mature
        } else {
            &mut report.young
        },
        recalled,
        predicted,
        ratio_s,
    );
    let timing = match ratio_i {
        r if r < 0.8 => &mut report.early,
        r if r <= 1.2 => &mut report.on_time,
        _ => &mut report.overdue,
    };
    add(timing, recalled, predicted, ratio_s);
    if mature && (0.8..=1.2).contains(&ratio_i) {
        add(&mut report.true_retention, recalled, predicted, ratio_s);
    }
    let tier = &mut report.tiers[edge_index(&TIER_EDGES, s)];
    add(&mut tier.total, recalled, predicted, ratio_s);
    let bin = &mut tier.bins[edge_index(&RATIO_EDGES, ratio_s)].count;
    add(bin, recalled, predicted, ratio_s);
}
