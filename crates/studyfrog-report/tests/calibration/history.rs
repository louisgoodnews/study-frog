//! The calibration report on a five-day simulated history, figure by figure.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::cognitive_complexity)] // tests may panic on failure

use super::*;

#[test]
fn test_on_a_simulated_history_shows_the_calibration_measure_is_computed_correctly() {
    // 5-day simulated history:
    // Day 1: Self rating = 4 (0.75), 10 reviews with 8 recalled (80% accuracy). Fam = 0.60
    // Day 2: Self rating = 3 (0.50), 10 reviews with 5 recalled (50% accuracy). Fam = 0.55
    // Day 3: Self rating = 5 (1.00), 10 reviews with 9 recalled (90% accuracy). Fam = 0.85
    // Day 4: Self rating = 4 (0.75), 10 reviews with 7 recalled (70% accuracy). Fam = 0.70
    // Day 5: Self rating = 2 (0.25), 10 reviews with 3 recalled (30% accuracy). Fam = 0.35

    let entries = vec![
        diary_point(
            Date {
                year: 2026,
                month: 11,
                day: 1,
            },
            &[("performance", 4)],
        ),
        diary_point(
            Date {
                year: 2026,
                month: 11,
                day: 2,
            },
            &[("performance", 3)],
        ),
        diary_point(
            Date {
                year: 2026,
                month: 11,
                day: 3,
            },
            &[("performance", 5)],
        ),
        diary_point(
            Date {
                year: 2026,
                month: 11,
                day: 4,
            },
            &[("performance", 4)],
        ),
        diary_point(
            Date {
                year: 2026,
                month: 11,
                day: 5,
            },
            &[("performance", 2)],
        ),
    ];

    let mut reviews: Vec<CalibrationReview> = Vec::new();
    let sim_days = [
        (1, 8, 2, 0.60),
        (2, 5, 5, 0.55),
        (3, 9, 1, 0.85),
        (4, 7, 3, 0.70),
        (5, 3, 7, 0.35),
    ];

    for (day, good, again, fam) in sim_days {
        let date = Date {
            year: 2026,
            month: 11,
            day,
        };
        for _ in 0..good {
            reviews.push(calibration_review(date, Rating::Good, Some(fam)));
        }
        for _ in 0..again {
            reviews.push(calibration_review(date, Rating::Again, Some(fam)));
        }
    }

    let report = calibration_report(&entries, &reviews);

    // Verify sample size counts
    assert_eq!(report.entries_used, 5);
    assert_eq!(report.reviews_evaluated, 50);
    assert_eq!(report.buckets.len(), 5);

    // Day 1: self 0.75, acc ~0.6392 -> gap ~0.1108
    let b1 = &report.buckets[0];
    assert_eq!(b1.entries, 1);
    assert_eq!(b1.reviews, 10);
    assert!((b1.self_score.unwrap() - 0.75).abs() < 1e-4);
    assert!((b1.accuracy.unwrap() - 0.6392).abs() < 1e-4);
    assert!((b1.familiarity.unwrap() - 0.60).abs() < 1e-4);
    assert!((b1.gap.unwrap() - 0.1108).abs() < 1e-4);

    // Overall mean self score = (0.75 + 0.50 + 1.00 + 0.75 + 0.25) / 5 = 0.65
    assert!((report.mean_self_score.unwrap() - 0.65).abs() < 1e-4);

    // Overall mean accuracy = 25.816625 / 50 = 0.5163
    assert!((report.mean_accuracy.unwrap() - 0.5163).abs() < 1e-4);

    // Overall mean familiarity = (10*0.60 + 10*0.55 + 10*0.85 + 10*0.70 + 10*0.35) / 50 = 0.61
    assert!((report.mean_familiarity.unwrap() - 0.61).abs() < 1e-4);

    // Mean delta = 0.6682725 / 5 = 0.1337
    assert!((report.delta.unwrap() - 0.1337).abs() < 1e-4);

    // Calibration score = 1.0 - 0.1337 = 0.8663
    assert!((report.score.unwrap() - 0.8663).abs() < 1e-4);

    assert_eq!(report.bias, CalibrationBias::Overconfident);
    assert_eq!(bias_label(report.bias), "Overconfident");
    assert!(!bias_explanation(report.bias).is_empty());
}
