//! A stack is the priority-weighted mean of its items.
#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure

use super::*;

#[test]
fn a_stack_is_the_priority_weighted_mean_of_its_items() {
    let f = |v: f32, c: f32| Familiarity {
        value: v,
        confidence: c,
    };
    assert!(stack_familiarity(&[]).is_none());
    let got = stack_familiarity(&[
        (Priority::Highest, f(1.0, 1.0)),
        (Priority::Lowest, f(0.0, 0.0)),
    ])
    .unwrap();
    assert!(
        (got.value - 0.8).abs() < 1e-6 && (got.confidence - 0.8).abs() < 1e-6,
        "weights 2 and 0.5"
    );
    let even = stack_familiarity(&[
        (Priority::Medium, f(0.2, 0.2)),
        (Priority::Medium, f(0.6, 1.0)),
    ])
    .unwrap();
    assert!((even.value - 0.4).abs() < 1e-6);
}
