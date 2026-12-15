//! Calibration between subjective diary ratings and measured review performance.
//! See `docs/specs/diary.md` Section 7.

use std::collections::BTreeSet;

use studyfrog_core::review::Rating;

pub use crate::calibration_types::*;

mod accuracy;
mod metrics;
mod report;

use accuracy::day_review_metrics;
pub use accuracy::review_accuracy;
use metrics::{compute_metrics, day_self_score};
pub use report::calibration_report;
