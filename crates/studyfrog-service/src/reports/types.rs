//! The types of the reports: the backtest result, the latency per mark and the whole bundle.

use studyfrog_core::event::Difficulty;
use studyfrog_report::backtest::BacktestError;
use studyfrog_report::latency::LatencyStats;
use studyfrog_report::retention::RetentionBucket;

use super::hints::HintReport;

/// Days the forecast covers.
pub const FORECAST_DAYS: usize = 30;
/// Days the backtest forecasts and compares.
pub const BACKTEST_DAYS: usize = 28;
/// Days of real history needed before the backtest uses it instead of a simulated one.
pub const MIN_REAL_HISTORY_DAYS: i64 = 56;

/// How good the forecast has been.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BacktestReport {
    /// The measured error, if it could be measured.
    pub error: Option<BacktestError>,
    /// True when the history was simulated because the real one is too short.
    pub simulated: bool,
}

/// Answer times of items the user marked one way.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MarkLatency {
    /// The mark (`None`: not marked).
    pub mark: Option<Difficulty>,
    /// Percentiles.
    pub stats: LatencyStats,
}

/// Everything the reports screen shows.
#[derive(Debug, Clone, PartialEq)]
pub struct ReportBundle {
    /// Reviews in the history.
    pub reviews: usize,
    /// Retention per gap bucket.
    pub retention: Vec<RetentionBucket>,
    /// Time to reveal an answer, all items.
    pub latency: Option<LatencyStats>,
    /// Counts per bin of the latency histogram.
    pub histogram: Vec<u32>,
    /// The same by the user's difficulty mark.
    pub by_mark: Vec<MarkLatency>,
    /// The hint figures: retention with and without a hint, the hint use by stack and week, the most hinted items.
    pub hints: HintReport,
    /// Expected reviews on each of the next days, starting today.
    pub forecast: Vec<f32>,
    /// How good such a forecast has been.
    pub backtest: BacktestReport,
    /// How familiar the user is with the items.
    pub familiarity: crate::fam_report::FamReport,
    /// Whether familiarity improves the predictions, replayed on the history.
    pub replay: studyfrog_report::replay::ReplayReport,
    /// The latest runs with their mode, pacing and time.
    pub runs: Vec<crate::run_history::RunSummary>,
    /// Metacognitive self-assessment calibration against measured performance.
    pub calibration: studyfrog_report::calibration::CalibrationReport,
    /// The behavioural analytics (EPIC-034).
    pub analytics: Box<crate::analytics::Analytics>,
    /// The cognitive profile: timing, velocity, weekly recall and calibration.
    pub cognitive: crate::cognitive_report::CognitiveProfile,
}
