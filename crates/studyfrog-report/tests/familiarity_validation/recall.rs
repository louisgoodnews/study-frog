//! Familiarity follows the true chance of recalling an item now.
#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure

use super::*;

fn rho_with(gap_factor: f32) -> f64 {
    // Spearman correlation of familiarity with the true probability of recall on day 200.
    let p = studyfrog_report::familiarity::FamParams {
        gap_factor,
        ..fam_params_default()
    };
    let ctx = FamContext::default();
    let mut pairs = Vec::new();
    for seed in 1..=3 {
        for (events, recall) in learner(seed) {
            let f = familiarity(&events, UnixMs(200 * DAY), &ctx, &p).unwrap();
            pairs.push((f.value, recall));
        }
    }
    spearman(&pairs)
}

#[test]
fn familiarity_follows_the_true_chance_of_recalling_an_item_now() {
    let spec = rho_with(0.0);
    let aware: Vec<(f32, f64)> = [2.0, 4.0, 8.0].iter().map(|k| (*k, rho_with(*k))).collect();
    println!(
        "Spearman with the true recall probability: specification {spec:.3}, gap-aware {aware:?}"
    );
    // Measured 0.376 (three seeds, 12 000 items): a moderate rank correlation, recorded in docs/specs/reports.md.
    assert!(
        spec > 0.3,
        "familiarity ranks items by how ready they are: {spec}"
    );
    assert!(
        aware.iter().all(|(_, r)| (*r - spec).abs() < 0.05),
        "the gap-aware fall changes little on this learner: {aware:?}"
    );
}
