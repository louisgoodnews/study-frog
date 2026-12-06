#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Workload against desired retention and the minimum recommended retention (STORY-0106).

mod common;

use common::{deck, setup};
use studyfrog_report::cmrr::{RETENTION_GRID, cmrr};
use studyfrog_srs::params::params_default;

#[test]
fn every_target_is_simulated_and_higher_targets_cost_more_reviews_at_the_top() {
    let r = cmrr(&deck(), &setup(30.0), &params_default());
    assert_eq!(r.days, 180);
    let targets: Vec<f32> = r.points.iter().map(|p| p.retention).collect();
    assert_eq!(targets, RETENTION_GRID);
    let at = |t: f32| {
        r.points
            .iter()
            .find(|p| (p.retention - t).abs() < 1e-6)
            .unwrap()
    };
    assert!(
        at(0.97).daily_reviews > at(0.90).daily_reviews * 1.4,
        "{:?} {:?}",
        at(0.97),
        at(0.90)
    );
    assert!(at(0.97).mean_retention > at(0.80).mean_retention);
    for p in &r.points {
        assert!(p.daily_minutes > 0.0 && p.memorized > 0.0);
        assert!((p.efficiency - p.memorized / p.daily_minutes).abs() < 1e-3);
    }
}

#[test]
fn the_recommendation_maximises_cards_per_minute_above_the_least_work() {
    let r = cmrr(&deck(), &setup(30.0), &params_default());
    let least = r.min_workload_retention.unwrap();
    let best = r.recommended.unwrap();
    assert!(best >= least);
    let min = r
        .points
        .iter()
        .map(|p| p.daily_minutes)
        .fold(f32::MAX, f32::min);
    assert_eq!(
        r.points
            .iter()
            .find(|p| p.daily_minutes == min)
            .unwrap()
            .retention,
        least
    );
    let top = r
        .points
        .iter()
        .filter(|p| p.retention >= least)
        .map(|p| p.efficiency)
        .fold(0.0_f32, f32::max);
    assert_eq!(
        r.points
            .iter()
            .find(|p| p.efficiency == top)
            .unwrap()
            .retention,
        best
    );
}
