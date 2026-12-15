//! Building the calibration types from diary entries, plain values and reviews.

use super::*;

/// Normalize a 1..=5 standard scale rating to 0.0..=1.0.
pub fn normalize_rating(rating: u8) -> f32 {
    (f32::from(rating.clamp(1, 5)) - 1.0) / 4.0
}

/// Create a [`DiaryRatingPoint`] from a slice of (key, score) tuples.
pub fn diary_point(date: Date, ratings: &[(&str, i64)]) -> DiaryRatingPoint {
    let mut map = BTreeMap::new();
    for (k, v) in ratings {
        map.insert((*k).to_owned(), RatingValue::Int(*v));
    }
    DiaryRatingPoint { date, ratings: map }
}

/// Create a [`DiaryRatingPoint`] from a [`DiaryEntry`].
pub fn diary_point_from_entry(e: &DiaryEntry) -> DiaryRatingPoint {
    DiaryRatingPoint {
        date: e.date,
        ratings: e.ratings.clone(),
    }
}

/// Create a [`CalibrationReview`].
pub fn calibration_review(
    date: Date,
    rating: Rating,
    familiarity: Option<f32>,
) -> CalibrationReview {
    CalibrationReview {
        date,
        rating,
        familiarity,
        difficulty: None,
        answer_ms: None,
        expected_ms: None,
    }
}
