//! Normalising one to five ratings, and averaging the scales of an entry.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::cognitive_complexity)] // tests may panic on failure

use super::*;

#[test]
fn normalize_rating_scales_one_to_five_linearly() {
    assert_eq!(normalize_rating(1), 0.0);
    assert_eq!(normalize_rating(2), 0.25);
    assert_eq!(normalize_rating(3), 0.50);
    assert_eq!(normalize_rating(4), 0.75);
    assert_eq!(normalize_rating(5), 1.00);
}

#[test]
fn entry_score_averages_available_calibration_scales() {
    let p = diary_point(
        Date {
            year: 2026,
            month: 11,
            day: 4,
        },
        &[("performance", 4), ("focus", 4), ("energy", 2)],
    );
    // (0.75 + 0.75 + 0.25) / 3 = 1.75 / 3 = 0.5833333
    let score = entry_score(&p.ratings).expect("score should exist");
    assert!((score - 0.5833).abs() < 0.001);
}
