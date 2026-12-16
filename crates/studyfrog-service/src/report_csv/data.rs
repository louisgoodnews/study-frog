//! The part of the reports that the CSV exports, borrowed from the report bundle.

use studyfrog_report::latency::LatencyStats;
use studyfrog_report::retention::RetentionBucket;

use crate::report_extras::ReportExtras;
use crate::reports::ReportBundle;
use crate::run_history::RunSummary;

/// What is exported, borrowed from the reports.
#[derive(Debug, Clone, Copy)]
pub struct ReportCsvData<'a> {
    /// Reviews in the history.
    pub reviews: usize,
    /// Retention per gap bucket.
    pub retention: &'a [RetentionBucket],
    /// Time to reveal an answer, all items.
    pub latency: Option<&'a LatencyStats>,
    /// Expected reviews on each of the next days, starting today.
    pub forecast: &'a [f32],
    /// Items per tenth of the familiarity scale.
    pub spread: [u32; 10],
    /// Items with no history yet.
    pub unscored: usize,
    /// The latest runs.
    pub runs: &'a [RunSummary],
    /// Every stack's numbers and the vault's totals, when they were measured.
    pub extras: Option<&'a ReportExtras>,
}

/// The part of the reports that is exported.
pub fn data_of(b: &ReportBundle) -> ReportCsvData<'_> {
    ReportCsvData {
        reviews: b.reviews,
        retention: &b.retention,
        latency: b.latency.as_ref(),
        forecast: &b.forecast,
        spread: b.familiarity.spread,
        unscored: b.familiarity.unscored,
        runs: &b.runs,
        extras: None,
    }
}
