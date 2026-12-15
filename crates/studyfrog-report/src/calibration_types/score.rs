//! The subjective score of a diary entry, normalised to 0.0..=1.0.

use super::*;

/// Extract the normalized subjective performance score (0.0..=1.0) from a ratings map.
pub fn entry_score(ratings: &BTreeMap<String, RatingValue>) -> Option<f32> {
    let mut scores = Vec::new();
    for key in CALIBRATION_SCALES {
        if let Some(val) = ratings.get(key).and_then(rating_standard_score) {
            scores.push(normalize_rating(val));
        }
    }
    if scores.is_empty() {
        for val in ratings.values().filter_map(rating_standard_score) {
            scores.push(normalize_rating(val));
        }
    }
    if scores.is_empty() {
        None
    } else {
        let sum: f32 = scores.iter().sum();
        Some(sum / scores.len() as f32)
    }
}
