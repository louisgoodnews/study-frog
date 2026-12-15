//! The survival report on the simulated history.

use super::*;

pub(super) fn survival(c: &mut Criterion) {
    let mut last = HashMap::new();
    let reviews: Vec<SurvivalReview> = history()
        .iter()
        .map(|r| SurvivalReview {
            item: r.item,
            rating: r.rating,
            elapsed_days: last
                .insert(r.item, r.day)
                .map_or(0.0, |d| (r.day - d) as f32),
        })
        .collect();
    println!("{} reviews", reviews.len());
    let p = params_default();
    c.bench_function("survival report (true retention, tier curves, fit)", |b| {
        b.iter(|| survival_report(black_box(&reviews), &p));
    });
}
