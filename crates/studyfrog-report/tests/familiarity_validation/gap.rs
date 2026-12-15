//! The gap-aware option changes nothing while gaps are short.
#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure

use super::*;

#[test]
fn the_gap_option_changes_nothing_while_gaps_are_short_so_the_accepted_examples_stand() {
    let events: Vec<FamEvent> = [0, 2, 6, 15, 40, 43, 60, 110, 170, 260]
        .iter()
        .map(|d| FamEvent::Rating {
            at: UnixMs(d * DAY),
            rating: Rating::Good,
            answer_ms: None,
            expected_ms: None,
        })
        .collect();
    let ctx = FamContext::default();
    let off = fam_params_default();
    let on = studyfrog_report::familiarity::FamParams {
        gap_factor: 4.0,
        ..off
    };
    let at = UnixMs(350 * DAY);
    let (a, b) = (
        familiarity(&events, at, &ctx, &off).unwrap().value,
        familiarity(&events, at, &ctx, &on).unwrap().value,
    );
    assert!(
        (a - b).abs() < 1e-6,
        "{a} vs {b}: the longest gap is 90 days, four times it is under a year"
    );
}
