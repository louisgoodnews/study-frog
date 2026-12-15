//! The replay entry point: split the history, fit on the earlier part and score the later one.

use super::*;

/// Replay the histories of `items` with FSRS `params`.
pub fn replay(items: &[ReplayItem], params: &Params) -> ReplayReport {
    let all = records(items, params);
    let enough = all.len() >= MIN_REVIEWS;
    let cut = if enough {
        (all.len() as f64 * TRAIN_SHARE) as usize
    } else {
        0
    };
    let used = if enough {
        fit(&all[..cut], params)
    } else {
        factor_params_default()
    };
    let tested = &all[cut..];
    let (plain, adj) = (
        loss(tested, |r| r.plain),
        loss(tested, |r| adjusted(r, &used, params)),
    );
    let verdict = match (enough, adj - plain) {
        (false, _) => Verdict::TooFewReviews,
        (true, d) if d < -MARGIN => Verdict::FactorHelps,
        (true, d) if d > MARGIN => Verdict::PlainBetter,
        _ => Verdict::Similar,
    };
    let workload = if all.is_empty() {
        0.0
    } else {
        all.iter()
            .map(|r| 1.0 / f64::from(factor(r, &used)))
            .sum::<f64>()
            / all.len() as f64
            - 1.0
    };
    ReplayReport {
        scored: all.len(),
        histories: items.len(),
        verdict,
        used,
        loss: (plain, adj),
        bins: calibration(tested, &used, params),
        workload_percent: (workload * 100.0) as f32,
    }
}
