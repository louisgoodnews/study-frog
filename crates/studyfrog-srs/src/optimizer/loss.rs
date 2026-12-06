//! The objective the optimizer minimizes: log-loss over review records, and its numerical gradient.

use super::curve::predict_retrievability;
use super::records::ReviewRecord;
use crate::params::DEFAULT_WEIGHTS;

/// Binary cross-entropy log-loss across review records with L2 regularization.
pub fn binary_cross_entropy_loss(
    weights: &[f32; 21],
    samples: &[ReviewRecord],
    l2_reg: f32,
) -> f32 {
    let bce = if samples.is_empty() {
        0.0
    } else {
        let sum: f32 = samples
            .iter()
            .map(|record| {
                let r = predict_retrievability(weights, record.elapsed_days, record.stability)
                    .clamp(1e-7, 1.0 - 1e-7);
                let y = if record.recalled { 1.0_f32 } else { 0.0_f32 };
                -(y * r.ln() + (1.0 - y) * (1.0 - r).ln())
            })
            .sum();
        sum / (samples.len() as f32)
    };

    let mut l2_sum = 0.0_f32;
    for i in 0..21 {
        let diff = weights[i] - DEFAULT_WEIGHTS[i];
        l2_sum += diff * diff;
    }

    bce + l2_reg * l2_sum
}

/// Numerical gradient estimation using central finite differences.
pub fn compute_numerical_gradients(
    weights: &[f32; 21],
    samples: &[ReviewRecord],
    l2_reg: f32,
    h: f32,
) -> [f32; 21] {
    let mut grads = [0.0_f32; 21];
    let mut perturbed = *weights;
    for i in 0..21 {
        let orig = weights[i];
        perturbed[i] = orig + h;
        let loss_pos = binary_cross_entropy_loss(&perturbed, samples, l2_reg);
        perturbed[i] = orig - h;
        let loss_neg = binary_cross_entropy_loss(&perturbed, samples, l2_reg);
        perturbed[i] = orig;
        grads[i] = (loss_pos - loss_neg) / (2.0 * h);
    }
    grads
}
