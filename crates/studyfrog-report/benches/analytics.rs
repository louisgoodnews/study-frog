//! The analytics of EPIC-034 on a simulated history of about 100,000 reviews (budgets in
//! docs/guides/BENCHMARKING.md).

use std::collections::HashMap;
use std::hint::black_box;

use criterion::{Criterion, criterion_group, criterion_main};
use studyfrog_report::backtest::DatedReview;
use studyfrog_report::retention_survival::{SurvivalReview, survival_report};
use studyfrog_report::simulate::{SimConfig, simulate_history};
use studyfrog_srs::params::params_default;

#[path = "analytics/curve_case.rs"]
mod curve_case;
#[path = "analytics/data.rs"]
mod data;
#[path = "analytics/forecast_case.rs"]
mod forecast_case;
#[path = "analytics/habits_case.rs"]
mod habits_case;
#[path = "analytics/leeches_case.rs"]
mod leeches_case;
#[path = "analytics/survival_case.rs"]
mod survival_case;

use curve_case::retention_curve;
use data::{deck, history, sim_setup};
use forecast_case::forecasts;
use habits_case::habits;
use leeches_case::leeches;
use survival_case::survival;

criterion_group!(
    benches,
    survival,
    habits,
    leeches,
    forecasts,
    retention_curve
);
criterion_main!(benches);
