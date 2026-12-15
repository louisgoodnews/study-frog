//! The default pacer input: the default pace and buffer, with a target of 0.9.

use super::*;

/// A pacer input with the default pace and buffer (3 days, target 0.9).
pub fn pacer_input(today: i64, exam_day: i64, mix: RatingMix) -> PacerInput {
    PacerInput {
        today,
        exam_day,
        target: 0.9,
        buffer_days: 3,
        mix,
        pace: pace_default(),
        seed: 1,
    }
}
