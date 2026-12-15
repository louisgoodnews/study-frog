//! Controlled delayed-retention validation gate (`SG-RISK-04`, Phase 4).
//!
//! Evaluates held-out delayed recall (`>= 7` days, plus 21-day slice) between serious-game
//! (`learn_run` / `PracticeOnly`) exposures and active-control (`Flip`/`Answer`) exposures
//! before any game mode may opt into `ScheduleEffect::UpdateSchedule`.
//! Complies with Invariant P1 (zero inherent `impl` blocks).

use studyfrog_core::uid::Uid;

mod constants;
mod gate;
mod stats;
mod types;
mod verdict;

pub use constants::{
    DEFAULT_MAX_ABS_CALIBRATION_BIAS, DEFAULT_MIN_DELAY_DAYS, DEFAULT_MIN_DUE_TIME_RATIO,
    DEFAULT_MIN_SAMPLES_PER_ARM, LONG_DELAY_DAYS,
};
pub use gate::evaluate_delayed_retention_gate;
pub use stats::cohens_d_binary;
use stats::{arm_accuracy, long_accuracy};
pub use types::{CohortArm, DelayedRecallSample, DelayedRetentionGateReport};
use verdict::decide_verdict;
