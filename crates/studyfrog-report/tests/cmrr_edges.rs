#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! CMRR edge cases: costly forgetting at low targets, and an empty deck (STORY-0106).

mod common;

use common::{deck, setup};
use studyfrog_report::cmrr::cmrr;
use studyfrog_report::sim_engine::SimSetup;
use studyfrog_srs::params::params_default;

#[test]
fn when_forgetting_is_costly_lower_targets_add_work() {
    // Intervals capped at 10 days: a lower target cannot space reviews further out, it only adds lapses.
    let p = studyfrog_srs::params::params_new(studyfrog_srs::params::DEFAULT_WEIGHTS, 0.9, 10);
    let s = SimSetup {
        trajectories: 8,
        ..setup(300.0)
    };
    let r = cmrr(&deck(), &s, &p);
    let least = r.min_workload_retention.unwrap();
    assert!(
        (0.86..=0.96).contains(&least),
        "forgetting costs five minutes, so the cheapest target is not the lowest: {least}"
    );
    let minutes = |t: f32| {
        r.points
            .iter()
            .find(|p| p.retention == t)
            .unwrap()
            .daily_minutes
    };
    assert!(
        minutes(0.75) > minutes(least) && minutes(0.97) > minutes(least),
        "a U-shaped curve"
    );
}

#[test]
fn an_empty_deck_recommends_nothing_and_seeds_repeat() {
    let p = params_default();
    let empty = cmrr(&[], &setup(30.0), &p);
    assert_eq!(
        (empty.recommended, empty.min_workload_retention),
        (None, None)
    );
    assert_eq!(
        cmrr(&deck(), &setup(30.0), &p),
        cmrr(&deck(), &setup(30.0), &p)
    );
}
