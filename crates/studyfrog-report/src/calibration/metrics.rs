//! The self-rating side of calibration: a day's mean self-score, and the gap, score and bias.

use super::*;

/// Mean self-rating of one day, and each rating on its own; none when no entry has a rating.
pub(super) fn day_self_score(entries: &[&DiaryRatingPoint]) -> (Option<f32>, Vec<f32>) {
    let scores: Vec<f32> = entries
        .iter()
        .filter_map(|e| entry_score(&e.ratings))
        .collect();
    if scores.is_empty() {
        (None, Vec::new())
    } else {
        let s: f32 = scores.iter().sum();
        (Some(s / scores.len() as f32), scores)
    }
}

/// The gap, its score and the bias: from the daily gaps when there are any, else from the overall means.
pub(super) fn compute_metrics(
    daily_gaps: &[f32],
    mean_self: Option<f32>,
    mean_acc: Option<f32>,
) -> (Option<f32>, Option<f32>, CalibrationBias) {
    let delta = if !daily_gaps.is_empty() {
        let sum: f32 = daily_gaps.iter().sum();
        Some(sum / daily_gaps.len() as f32)
    } else {
        match (mean_self, mean_acc) {
            (Some(s), Some(a)) => Some(s - a),
            _ => None,
        }
    };

    let score = if !daily_gaps.is_empty() {
        let abs_err: f32 =
            daily_gaps.iter().map(|g| g.abs()).sum::<f32>() / daily_gaps.len() as f32;
        Some((1.0 - abs_err).clamp(0.0, 1.0))
    } else {
        delta.map(|d| (1.0 - d.abs()).clamp(0.0, 1.0))
    };

    let bias = match delta {
        Some(d) if d > 0.05 => CalibrationBias::Overconfident,
        Some(d) if d < -0.05 => CalibrationBias::Underconfident,
        _ => CalibrationBias::WellCalibrated,
    };

    (delta, score, bias)
}
