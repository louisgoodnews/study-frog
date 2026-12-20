//! Reporting and forecasting: retention by interval, answer latency, projected review load, and a
//! backtest of that projection. All pure; the service layer reads the history and calls these.

pub mod backtest;
mod backtest_error;
pub mod bio;
pub mod calibration;
pub mod calibration_types;
pub mod chronotype;
pub mod cmrr;
pub mod complexity_baseline;
pub mod confusion;
pub mod difficulty;
pub mod exam_pacer;
pub mod explore;
pub mod familiarity;
mod familiarity_types;
pub mod fatigue;
pub mod hint_latency;
pub mod hint_report;
pub mod forecast;
pub mod forecast_sim;
pub mod format_compare;
pub mod format_fit;
pub mod format_suggest;
pub mod latency;
pub mod leech;
pub mod replay;
pub mod retention;
pub mod retention_gate;
pub mod retention_survival;
pub mod session_log;
pub mod sim_engine;
mod sim_review;
mod sim_types;
pub mod simulate;
mod survival_types;
