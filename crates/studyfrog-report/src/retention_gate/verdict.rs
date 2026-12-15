//! The verdict: the first failed criterion, or a pass, with the reason written for the user.

use super::*;

/// Checks the criteria in order and returns the first failure, or a pass, with its reason.
pub(super) fn decide_verdict(
    n_game: usize,
    n_control: usize,
    min_samples: usize,
    cohens_d: f64,
    bias: f64,
    due_ratio: f64,
) -> (bool, String) {
    if n_game < min_samples || n_control < min_samples {
        return (
            false,
            format!(
                "Insufficient held-out delayed samples (game={n_game}, control={n_control}, required={min_samples}). Remain PracticeOnly."
            ),
        );
    }
    if cohens_d < 0.0 {
        return (
            false,
            format!("Delayed retention effect size d={cohens_d:.3} < 0.0 vs. active control."),
        );
    }
    if bias.abs() > DEFAULT_MAX_ABS_CALIBRATION_BIAS {
        return (
            false,
            format!(
                "FSRS calibration bias {bias:+.3} exceeds +/-{DEFAULT_MAX_ABS_CALIBRATION_BIAS:.2}."
            ),
        );
    }
    if due_ratio < DEFAULT_MIN_DUE_TIME_RATIO {
        return (
            false,
            format!(
                "Time-on-due-cards ratio {due_ratio:.2} is below {DEFAULT_MIN_DUE_TIME_RATIO:.2}."
            ),
        );
    }
    (
        true,
        format!("Passed Phase 4 gate: d={cohens_d:.3}, bias={bias:+.3}, due_ratio={due_ratio:.2}."),
    )
}
