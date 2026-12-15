//! The bias kinds on simulated histories, and the safe defaults for empty input.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::cognitive_complexity)] // tests may panic on failure

use super::*;

#[test]
fn simulated_overconfident_history_detects_overconfidence_bias() {
    let date = Date {
        year: 2026,
        month: 11,
        day: 4,
    };
    // User rates 5 (1.00), but only 2 of 10 items recalled (20% accuracy).
    let entries = vec![diary_point(date, &[("performance", 5)])];
    let mut reviews = Vec::new();
    for _ in 0..2 {
        reviews.push(calibration_review(date, Rating::Good, Some(0.3)));
    }
    for _ in 0..8 {
        reviews.push(calibration_review(date, Rating::Again, Some(0.2)));
    }

    let report = calibration_report(&entries, &reviews);
    assert_eq!(report.entries_used, 1);
    assert_eq!(report.reviews_evaluated, 10);
    assert_eq!(report.mean_self_score, Some(1.0));
    assert!((report.mean_accuracy.unwrap() - 0.15215).abs() < 1e-4);
    assert!((report.delta.unwrap() - 0.84785).abs() < 1e-4);
    assert_eq!(report.bias, CalibrationBias::Overconfident);
    assert_eq!(bias_label(report.bias), "Overconfident");
}

#[test]
fn simulated_underconfident_history_detects_underconfidence_bias() {
    let date = Date {
        year: 2026,
        month: 11,
        day: 4,
    };
    // User rates 1 (0.00), but 9 of 10 items recalled (with high familiarity).
    let entries = vec![diary_point(date, &[("performance", 1)])];
    let mut reviews = Vec::new();
    for _ in 0..9 {
        reviews.push(calibration_review(date, Rating::Good, Some(0.85)));
    }
    for _ in 0..1 {
        reviews.push(calibration_review(date, Rating::Again, Some(0.8)));
    }

    let report = calibration_report(&entries, &reviews);
    assert_eq!(report.entries_used, 1);
    assert_eq!(report.reviews_evaluated, 10);
    assert_eq!(report.mean_self_score, Some(0.0));
    assert!((report.mean_accuracy.unwrap() - 0.7478).abs() < 1e-4);
    assert!((report.delta.unwrap() - (-0.7478)).abs() < 1e-4);
    assert_eq!(report.bias, CalibrationBias::Underconfident);
    assert_eq!(bias_label(report.bias), "Underconfident");
}

#[test]
fn empty_inputs_produce_safe_defaults() {
    let report = calibration_report(&[], &[]);
    assert_eq!(report.entries_used, 0);
    assert_eq!(report.reviews_evaluated, 0);
    assert_eq!(report.mean_self_score, None);
    assert_eq!(report.mean_accuracy, None);
    assert_eq!(report.mean_familiarity, None);
    assert_eq!(report.delta, None);
    assert_eq!(report.score, None);
    assert_eq!(report.bias, CalibrationBias::WellCalibrated);
    assert!(report.buckets.is_empty());
}
