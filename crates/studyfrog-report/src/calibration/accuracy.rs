//! Measured recall accuracy: one review's weight, and a day's mean accuracy, familiarity and recall count.

use super::*;

/// Calculated recall accuracy for an individual review based on rating, item familiarity/novelty,
/// and reading speed latency.
pub fn review_accuracy(r: &CalibrationReview) -> f32 {
    let rating_weight = match r.rating {
        Rating::Again => 0.0,
        Rating::Hard => 0.60,
        Rating::Good => 0.85,
        Rating::Easy => 1.00,
    };
    if rating_weight == 0.0 {
        return 0.0;
    }
    // Items that have been viewed repeatedly and matured have proven stability.
    // Rather than heavily penalizing new items (which crushed recall accuracy to ~20%),
    // familiarity acts as a subtle confidence weight (0.85 for brand new, 1.00 for fully mature).
    let fam = r.familiarity.unwrap_or(0.2).clamp(0.0, 1.0);
    let fam_weight = 0.85 + 0.15 * fam;

    // View latency vs expected reading speed: prolonged hesitation indicates struggling retrieval.
    let latency_weight = match (r.answer_ms, r.expected_ms) {
        (Some(ans), Some(exp)) if exp > 0 => {
            let ratio = exp as f32 / ans.max(exp) as f32;
            0.85 + 0.15 * ratio.clamp(0.0, 1.0)
        }
        _ => 1.0,
    };

    // When item difficulty is known, scale accuracy so mastering hard material is properly recognized:
    let diff_weight = match r.difficulty {
        Some(d) => {
            let norm = (d.clamp(1.0, 10.0) - 1.0) / 9.0;
            1.0 + 0.15 * norm
        }
        None => 1.0,
    };

    (rating_weight * fam_weight * latency_weight * diff_weight).clamp(0.0, 1.0)
}

/// Mean accuracy, mean familiarity and the number recalled for one day's reviews.
pub(super) fn day_review_metrics(
    reviews: &[&CalibrationReview],
) -> (Option<f32>, Option<f32>, usize) {
    if reviews.is_empty() {
        return (None, None, 0);
    }
    let total_acc: f32 = reviews.iter().map(|r| review_accuracy(r)).sum();
    let mean_acc = total_acc / reviews.len() as f32;
    let recalled = reviews.iter().filter(|r| r.rating != Rating::Again).count();
    let fam_vals: Vec<f32> = reviews.iter().filter_map(|r| r.familiarity).collect();
    let fam = if fam_vals.is_empty() {
        None
    } else {
        let sum: f32 = fam_vals.iter().sum();
        Some(sum / fam_vals.len() as f32)
    };
    (Some(mean_acc), fam, recalled)
}
