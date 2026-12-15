//! The survival report: its figures, built from the reviews of every item.

use super::*;

/// The lower median of `v`, or none when it is empty.
fn median(mut v: Vec<f32>) -> Option<f32> {
    v.sort_by(f32::total_cmp);
    v.get(v.len().checked_sub(1)? / 2).copied()
}

/// True retention, retention by maturity and timing, and the forgetting curves of every stability tier.
pub fn survival_report(reviews: &[SurvivalReview], p: &Params) -> SurvivalReport {
    let mut report = SurvivalReport {
        tiers: empty_tiers(),
        ..SurvivalReport::default()
    };
    let mut states: HashMap<u64, MemState> = HashMap::new();
    for r in reviews {
        let next = match states.get(&r.item) {
            None => initial_state(r.rating, p),
            Some(prev) => {
                if r.elapsed_days >= 1.0 {
                    count(&mut report, prev, r.rating, r.elapsed_days, p);
                }
                next_state(prev, r.rating, r.elapsed_days, p)
            }
        };
        states.insert(r.item, next);
    }
    for t in &mut report.tiers {
        t.rmse = rmse(&t.bins);
    }
    report.memory_scale = fit_memory_scale(&report.tiers, p);
    let typical = median(states.values().map(|s| s.stability).collect());
    report.model_half_life_days = typical.map(|s| half_life_days(s, p));
    report.half_life_days = report
        .memory_scale
        .zip(report.model_half_life_days)
        .map(|(m, h)| m * h);
    report
}
