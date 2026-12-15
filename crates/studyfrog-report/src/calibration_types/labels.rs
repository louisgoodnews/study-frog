//! The label and the guidance text shown for each calibration bias.

use super::*;

/// Human-readable label for a [`CalibrationBias`].
pub fn bias_label(bias: CalibrationBias) -> &'static str {
    match bias {
        CalibrationBias::WellCalibrated => "Accurately calibrated",
        CalibrationBias::Overconfident => "Overconfident",
        CalibrationBias::Underconfident => "Underconfident",
    }
}

/// Explanatory guidance for a [`CalibrationBias`].
pub fn bias_explanation(bias: CalibrationBias) -> &'static str {
    match bias {
        CalibrationBias::WellCalibrated => {
            "Your self-ratings closely match your measured recall performance."
        }
        CalibrationBias::Overconfident => {
            "You tend to rate your grasp higher than your measured review accuracy."
        }
        CalibrationBias::Underconfident => {
            "You tend to underestimate your grasp; measured recall is higher than your self-ratings."
        }
    }
}
