//! Effect size and accuracy of the held-out samples.

use super::*;

/// Compute pooled Cohen's `d` for two binary recall proportions.
pub fn cohens_d_binary(p_treat: f64, n_treat: usize, p_ctrl: f64, n_ctrl: usize) -> f64 {
    if n_treat < 2 || n_ctrl < 2 {
        return 0.0;
    }
    let var_t = (p_treat * (1.0 - p_treat)).max(1e-6);
    let var_c = (p_ctrl * (1.0 - p_ctrl)).max(1e-6);
    let nt = n_treat as f64;
    let nc = n_ctrl as f64;
    let pooled = (((nt - 1.0) * var_t + (nc - 1.0) * var_c) / (nt + nc - 2.0)).sqrt();
    if pooled <= 1e-9 {
        0.0
    } else {
        (p_treat - p_ctrl) / pooled
    }
}

/// Share of the samples whose held-out recall succeeded; no samples give zero.
pub(super) fn arm_accuracy(samples: &[&DelayedRecallSample]) -> f64 {
    if samples.is_empty() {
        return 0.0;
    }
    let ok = samples.iter().filter(|s| s.recalled).count();
    ok as f64 / samples.len() as f64
}

/// Accuracy over the samples at or past the long-horizon delay, or none when there are none.
pub(super) fn long_accuracy(samples: &[&DelayedRecallSample]) -> Option<f64> {
    let long: Vec<&DelayedRecallSample> = samples
        .iter()
        .copied()
        .filter(|s| s.delay_days >= LONG_DELAY_DAYS)
        .collect();
    if long.is_empty() {
        None
    } else {
        Some(arm_accuracy(&long))
    }
}
