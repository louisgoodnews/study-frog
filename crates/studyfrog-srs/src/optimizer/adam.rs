//! The Adam optimizer: its configuration, its result, and the run that fits the weights.

use super::bounds::clamp_weights;
use super::loss::{binary_cross_entropy_loss, compute_numerical_gradients};
use super::records::ReviewRecord;
use crate::params::DEFAULT_WEIGHTS;

/// Configuration for the Adam gradient descent optimizer.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AdamConfig {
    /// Step size scaling factor.
    pub learning_rate: f32,
    /// Exponential decay rate for first moment estimates.
    pub beta1: f32,
    /// Exponential decay rate for second moment estimates.
    pub beta2: f32,
    /// Numerical stabilizer preventing division by zero.
    pub epsilon: f32,
    /// Maximum optimization epochs to run.
    pub max_epochs: usize,
    /// Regularization coefficient pulling weights toward published defaults.
    pub l2_weight: f32,
}

/// Published default configuration for Adam optimization.
pub fn default_adam_config() -> AdamConfig {
    AdamConfig {
        learning_rate: 0.01,
        beta1: 0.9,
        beta2: 0.999,
        epsilon: 1e-8,
        max_epochs: 50,
        l2_weight: 0.001,
    }
}

/// Results produced by parameter optimization.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OptimizationResult {
    /// Optimized 21-parameter weight vector.
    pub optimized_weights: [f32; 21],
    /// Objective loss before optimization.
    pub initial_loss: f32,
    /// Objective loss after optimization.
    pub final_loss: f32,
    /// Number of epochs executed.
    pub epochs_run: usize,
}

/// Calibrate FSRS weights to historical review samples using Adam gradient descent.
pub fn optimize_fsrs_parameters(
    samples: &[ReviewRecord],
    initial_weights: Option<[f32; 21]>,
    config: &AdamConfig,
) -> OptimizationResult {
    let mut weights = initial_weights.unwrap_or(DEFAULT_WEIGHTS);
    clamp_weights(&mut weights);

    let initial_loss = binary_cross_entropy_loss(&weights, samples, config.l2_weight);
    let mut m = [0.0_f32; 21];
    let mut v = [0.0_f32; 21];
    let h = 1e-4_f32;
    let mut epochs_run = 0;

    for epoch in 1..=config.max_epochs {
        epochs_run = epoch;
        let grads = compute_numerical_gradients(&weights, samples, config.l2_weight, h);

        let beta1_t = config.beta1.powi(epoch as i32);
        let beta2_t = config.beta2.powi(epoch as i32);
        let bc1 = (1.0 - beta1_t).max(1e-8);
        let bc2 = (1.0 - beta2_t).max(1e-8);

        for i in 0..21 {
            let g = grads[i];
            m[i] = config.beta1 * m[i] + (1.0 - config.beta1) * g;
            v[i] = config.beta2 * v[i] + (1.0 - config.beta2) * g * g;

            let m_hat = m[i] / bc1;
            let v_hat = v[i] / bc2;

            weights[i] -= config.learning_rate * m_hat / (v_hat.sqrt() + config.epsilon);
        }

        clamp_weights(&mut weights);
    }

    let final_loss = binary_cross_entropy_loss(&weights, samples, config.l2_weight);

    OptimizationResult {
        optimized_weights: weights,
        initial_loss,
        final_loss,
        epochs_run,
    }
}
