//! The reports: retention, answer latency and the review-load forecast with its backtest.

mod backtest;
mod build;
mod day;
mod latency;
mod types;

pub use self::build::{build_reports, build_reports_local, build_reports_with};
pub use self::types::{
    BACKTEST_DAYS, BacktestReport, FORECAST_DAYS, MIN_REAL_HISTORY_DAYS, MarkLatency, ReportBundle,
};
