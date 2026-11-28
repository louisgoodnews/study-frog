//! The numbers behind the plain-language progress analysis (STORY-0254). They are read from the local reports
//! and the home summary of the open vault and reduced to plain data, so the prompt can only quote what was measured.

use studyfrog_report::calibration_types::CalibrationBias;
use studyfrog_report::retention::RetentionBucket;

use studyfrog_core::time::UnixMs;

use crate::home::{HomeSummary, StackDue};
use crate::reports::{ReportBundle, build_reports_local};
use crate::session::{ServiceError, VaultSession};
use crate::timezone::{local_day_window, local_offset_minutes};

/// How many stubborn items, weak spots and busy stacks the analysis names.
pub const TOP_N: usize = 3;

/// How well the self-ratings agreed with the measured recall.
#[derive(Debug, Clone, PartialEq)]
pub struct Confidence {
    /// Too sure, too unsure, or about right.
    pub bias: CalibrationBias,
    /// The average self-rating, in percent, when there were any.
    pub self_percent: Option<f32>,
    /// The share of reviews remembered, in percent, when there were any.
    pub measured_percent: Option<f32>,
}

/// An item the user knows least.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WeakSpot {
    /// Its title.
    pub title: String,
    /// How familiar the user is with it, in percent.
    pub familiar_percent: u8,
}

/// A stack with reviews waiting.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BusyStack {
    /// Its title.
    pub title: String,
    /// Items due now.
    pub due: usize,
}

/// Every number the analysis may quote. Empty or `None` means the vault has no such data yet.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ProgressMetrics {
    /// Reviews in the whole history.
    pub reviews_total: usize,
    /// Reviews made today.
    pub reviews_today: u32,
    /// Consecutive days with a review.
    pub streak_days: u32,
    /// Items due now.
    pub due_now: usize,
    /// Items never reviewed.
    pub new_items: usize,
    /// Items in today's run (due plus the new ones the limits allow).
    pub ready_today: usize,
    /// The share of reviews remembered when asked again after a gap, in percent.
    pub recall_percent: Option<f32>,
    /// Reviews expected over the next seven days.
    pub expected_next_week: f32,
    /// Self-rating against measured recall, when there is enough data.
    pub confidence: Option<Confidence>,
    /// Items that keep being forgotten or take far too long, strongest first.
    pub stubborn_total: usize,
    /// The first few of those, by title.
    pub stubborn: Vec<String>,
    /// The items the user knows least.
    pub weak_spots: Vec<WeakSpot>,
    /// The stacks with the most due items.
    pub busy_stacks: Vec<BusyStack>,
}

/// The share of all reviews remembered, over every gap bucket that has reviews.
pub fn recall_of(buckets: &[RetentionBucket]) -> Option<f32> {
    let (reviews, recalled) = buckets
        .iter()
        .fold((0u32, 0u32), |(r, k), b| (r + b.reviews, k + b.recalled));
    (reviews > 0).then(|| recalled as f32 / reviews as f32 * 100.0)
}

/// The next seven days of the forecast.
fn week_of(forecast: &[f32]) -> f32 {
    forecast.iter().take(7).sum()
}

/// The confidence block, when calibration has any reviews to compare.
fn confidence_of(bundle: &ReportBundle) -> Option<Confidence> {
    let c = &bundle.calibration;
    (c.reviews_evaluated > 0).then(|| Confidence {
        bias: c.bias,
        self_percent: c.mean_self_score.map(|v| v * 100.0),
        measured_percent: c.mean_accuracy.map(|v| v * 100.0),
    })
}

/// The stubborn items: the total and the first [`TOP_N`] titles.
fn stubborn_of(bundle: &ReportBundle) -> (usize, Vec<String>) {
    let leeches = &bundle.analytics.leeches;
    let titles = leeches
        .iter()
        .take(TOP_N)
        .map(|l| l.title.clone())
        .collect();
    (leeches.len(), titles)
}

/// Reduce the reports and the home summary to the numbers the analysis quotes.
pub fn metrics_of(bundle: &ReportBundle, home: &HomeSummary) -> ProgressMetrics {
    let (stubborn_total, stubborn) = stubborn_of(bundle);
    let mut busy: Vec<&StackDue> = home.stacks.iter().filter(|s| s.due > 0).collect();
    busy.sort_by_key(|s| std::cmp::Reverse(s.due));
    ProgressMetrics {
        reviews_total: bundle.reviews,
        reviews_today: home.reviews_today,
        streak_days: home.streak_days,
        due_now: home.due_now,
        new_items: home.new_items,
        ready_today: home.ready_today,
        recall_percent: recall_of(&bundle.retention),
        expected_next_week: week_of(&bundle.forecast),
        confidence: confidence_of(bundle),
        stubborn_total,
        stubborn,
        weak_spots: home
            .attention
            .iter()
            .take(TOP_N)
            .map(|a| WeakSpot {
                title: a.title.clone(),
                familiar_percent: a.percent,
            })
            .collect(),
        busy_stacks: busy
            .into_iter()
            .take(TOP_N)
            .map(|s| BusyStack {
                title: s.title.clone(),
                due: s.due,
            })
            .collect(),
    }
}

/// The metrics of the open vault at `now`, computed locally.
pub fn progress_metrics(
    session: &VaultSession,
    now: UnixMs,
) -> Result<ProgressMetrics, ServiceError> {
    let bundle = build_reports_local(session, now)?;
    let home = crate::home::home_summary(
        session,
        now,
        local_offset_minutes(now),
        local_day_window(now),
    )?;
    Ok(metrics_of(&bundle, &home))
}
