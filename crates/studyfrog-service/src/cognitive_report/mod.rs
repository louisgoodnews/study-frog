//! The cognitive profile (STORY-0178): how the user recalls, read from the review history. Pure.
//!
//! The history holds the answer time, the time the words should take, and the rating. Semantic
//! scores and stability are not stored, so the profile uses the rating (passing means Good or Easy)
//! and the timing instead.

use crate::cognitive_curves::{latency_bins, semantic_trend, velocity_curve};
use crate::cognitive_items::ItemDifficulty;
use crate::schedule_compare::ScheduleCompare;
use studyfrog_core::review::Rating;
use studyfrog_report::difficulty::learning_velocity;
use studyfrog_store::reports::HistoryRow;
use studyfrog_store::telemetry::TelemetryPoint;

mod calibration;
mod max_points;

use calibration::*;
pub use max_points::*;
