#![allow(clippy::unwrap_used, clippy::expect_used, clippy::cognitive_complexity)] // tests may panic on failure
//! Tests for self-assessment calibration against measured review performance.

use studyfrog_core::civil::Date;
use studyfrog_core::review::Rating;
use studyfrog_report::calibration::{
    CalibrationBias, CalibrationReview, bias_explanation, bias_label, calibration_report,
    calibration_review, diary_point, entry_score, normalize_rating,
};

#[path = "calibration/bias.rs"]
mod bias;
#[path = "calibration/history.rs"]
mod history;
#[path = "calibration/scores.rs"]
mod scores;
