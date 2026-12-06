//! The FSRS-6 forgetting curve: predicted recall probability over elapsed time.

use super::bounds::{PARAM_LOWER_BOUNDS, PARAM_UPPER_BOUNDS};
use crate::stability::STABILITY_MIN;

/// Probability of recall predicted by FSRS-6 forgetting curve.
pub fn predict_retrievability(weights: &[f32; 21], elapsed_days: f32, stability: f32) -> f32 {
    let s = stability.max(STABILITY_MIN);
    let t = elapsed_days.max(0.0);
    let decay = -weights[20].clamp(PARAM_LOWER_BOUNDS[20], PARAM_UPPER_BOUNDS[20]);
    let factor = 0.9_f32.powf(1.0 / decay) - 1.0;
    (1.0 + factor * (t / s)).powf(decay)
}
