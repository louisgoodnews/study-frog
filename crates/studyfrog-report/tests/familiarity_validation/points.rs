//! The (familiarity, recalled) points of a simulated history, one per review.
#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure

use super::*;

pub(super) fn points_for(seed: u64) -> Vec<(f32, bool)> {
    let history = simulate_history(
        &SimConfig {
            seed,
            days: 200,
            new_per_day: 20,
            miss_percent: 10,
        },
        &params_default(),
    );
    let (p, ctx) = (fam_params_default(), FamContext::default());
    let mut seen: HashMap<u64, Vec<FamEvent>> = HashMap::new();
    let mut points = Vec::new();
    for r in &history {
        let at = UnixMs(r.day * DAY);
        let before = seen.entry(r.item).or_default();
        if let Some(f) = familiarity(before, at, &ctx, &p) {
            points.push((f.value, r.rating != Rating::Again));
        }
        before.push(FamEvent::Rating {
            at,
            rating: r.rating,
            answer_ms: None,
            expected_ms: None,
        });
    }
    points
}
