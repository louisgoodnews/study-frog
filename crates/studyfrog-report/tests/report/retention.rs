//! Retention counted per gap, and the nearest-rank percentiles of answer times.
#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure

use super::*;

fn point(rating: Rating, elapsed_days: f32) -> ReviewPoint {
    ReviewPoint {
        rating,
        elapsed_days,
    }
}

#[test]
fn retention_is_counted_per_gap_and_ignores_same_day_reviews() {
    let points = [
        point(Rating::Good, 1.0),
        point(Rating::Again, 1.0),
        point(Rating::Easy, 3.2),
        point(Rating::Good, 4.0),
        point(Rating::Hard, 200.0),
        point(Rating::Good, 0.2), // the same day: not a spaced review
    ];
    let curve = retention_curve(&points);
    let at = |from: u32| curve.iter().find(|b| b.from_days == from).unwrap();
    assert_eq!((at(1).reviews, at(1).recalled), (2, 1));
    assert_eq!(retention_rate(at(1)), Some(0.5));
    assert_eq!(
        (at(3).reviews, at(3).recalled),
        (2, 2),
        "3 and 4 days share a bucket"
    );
    assert_eq!((at(91).reviews, at(91).to_days), (1, u32::MAX));
    assert_eq!(retention_rate(at(8)), None, "an empty bucket has no rate");
    assert_eq!(curve.iter().map(|b| b.reviews).sum::<u32>(), 5);
}
