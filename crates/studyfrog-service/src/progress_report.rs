//! The numbers behind the plain-language progress analysis (STORY-0254). They are read from the local reports
//! and the home summary of the open vault and reduced to plain data, so the prompt can only quote what was measured.

use studyfrog_report::retention::RetentionBucket;

use studyfrog_core::time::UnixMs;

use crate::home::{HomeSummary, StackDue};
use crate::reports::{ReportBundle, build_reports_local};
use crate::session::{ServiceError, VaultSession};
use crate::timezone::{local_day_window, local_offset_minutes};

pub use self::types::{BusyStack, Confidence, ProgressMetrics, WeakSpot};

mod types;

/// How many stubborn items, weak spots and busy stacks the analysis names.
pub const TOP_N: usize = 3;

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
