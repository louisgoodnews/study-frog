#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Retention, latency, forecast and its backtest.

use proptest::prelude::*;
use studyfrog_core::event::{Difficulty, EventKind, RunEvent};
use studyfrog_core::review::Rating;
use studyfrog_core::uid::Uid;
use studyfrog_report::backtest::{backtest, compare, estimate_model};
use studyfrog_report::forecast::{Model, ScheduledItem, forecast, model_default};
use studyfrog_report::latency::{FlipSample, flip_samples, histogram, latency_stats, percentile};
use studyfrog_report::retention::{ReviewPoint, retention_curve, retention_rate};
use studyfrog_report::simulate::{SimConfig, simulate_history};
use studyfrog_srs::params::params_default;

#[path = "report/flips.rs"]
mod flips;
#[path = "report/forecast.rs"]
mod forecast;
#[path = "report/latency.rs"]
mod latency;
#[path = "report/properties.rs"]
mod properties;
#[path = "report/retention.rs"]
mod retention;
#[path = "report/simulated.rs"]
mod simulated;
