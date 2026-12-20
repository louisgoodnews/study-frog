//! Builds the whole report bundle at one instant, from the vault's history and settings.

use studyfrog_core::time::UnixMs;
use studyfrog_report::backtest::estimate_model;
use studyfrog_report::forecast::{ScheduledItem, forecast};
use studyfrog_report::latency::{flip_samples, histogram, latency_stats};
use studyfrog_report::retention::{ReviewPoint, retention_curve};
use studyfrog_store::hint_rows::load_hint_rows;
use studyfrog_store::reports::{load_all_events, load_review_history, load_scheduled};
use studyfrog_store::telemetry::load_telemetry_range;

use crate::session::{ServiceError, VaultSession, current_settings};
use crate::settings::params_for;

use super::backtest::backtest_report;
use super::day::{dated, day_of};
use super::hints::hint_report;
use super::latency::latency_by_mark;
use super::types::{FORECAST_DAYS, ReportBundle};

/// Compute all reports at `now` (`offset_minutes` is the local UTC offset, used for every instant).
pub fn build_reports(
    session: &VaultSession,
    now: UnixMs,
    offset_minutes: i32,
) -> Result<ReportBundle, ServiceError> {
    build_reports_with(session, now, &|_| offset_minutes)
}

/// Compute all reports at `now` in the system time zone, each review placed with the offset of its own instant.
pub fn build_reports_local(
    session: &VaultSession,
    now: UnixMs,
) -> Result<ReportBundle, ServiceError> {
    build_reports_with(session, now, &|at| {
        crate::timezone::local_offset_minutes(UnixMs(at))
    })
}

/// Compute all reports at `now`; `offset_of` gives the local UTC offset at an instant (Unix milliseconds).
pub fn build_reports_with(
    session: &VaultSession,
    now: UnixMs,
    offset_of: &dyn Fn(i64) -> i32,
) -> Result<ReportBundle, ServiceError> {
    let offset_minutes = offset_of(now.0);
    let store = ServiceError::Store;
    let params = params_for(&current_settings(session), None);
    let rows = load_review_history(&session.conn).map_err(store)?;
    let telemetry = load_telemetry_range(&session.conn, i64::MIN, i64::MAX).map_err(store)?;
    let points: Vec<ReviewPoint> = rows
        .iter()
        .map(|r| ReviewPoint {
            rating: r.rating,
            elapsed_days: r.elapsed_days,
        })
        .collect();
    let history = dated(&rows, offset_minutes);
    let today = day_of(now.0, offset_minutes);

    let events = load_all_events(&session.conn).map_err(ServiceError::Store)?;
    let samples = flip_samples(&events);
    let mut all: Vec<u32> = samples.iter().map(|s| s.ms).collect();
    let bins = histogram(&all);
    let items: Vec<ScheduledItem> = load_scheduled(&session.conn)
        .map_err(ServiceError::Store)?
        .into_iter()
        .map(|(due_ms, interval)| ScheduledItem {
            due_day: day_of(due_ms, offset_minutes),
            interval_days: interval,
        })
        .collect();
    let model = estimate_model(&history, today);
    let mut cognitive = crate::cognitive_report::profile(&rows, &telemetry);
    let titles = crate::cognitive_items::titles_of(
        &studyfrog_store::analytics_rows::load_item_facts(&session.conn).map_err(store)?,
    );
    cognitive.item_difficulty = crate::cognitive_items::item_difficulties(&telemetry, &titles);
    cognitive.schedule = Some(crate::schedule_compare::compare_second_reviews(
        &rows, &params,
    ));
    let hint_rows = load_hint_rows(&session.conn).map_err(store)?;
    let title_of: std::collections::HashMap<studyfrog_core::uid::Uid, String> = titles
        .iter()
        .map(|(uid, (title, _))| (*uid, title.clone()))
        .collect();
    let stack_of: std::collections::HashMap<studyfrog_core::uid::Uid, String> =
        studyfrog_store::overview::load_overview(&session.conn)
            .map_err(store)?
            .stacks
            .into_iter()
            .map(|s| (s.uid, s.title))
            .collect();
    let percents = crate::fam_report::item_percents(&session.conn, now).map_err(store)?;
    Ok(ReportBundle {
        reviews: rows.len(),
        hints: hint_report(
            &hint_rows,
            &events,
            &title_of,
            &stack_of,
            &percents,
            offset_minutes,
        ),
        cognitive,
        retention: retention_curve(&points),
        latency: latency_stats(&mut all),
        histogram: bins,
        by_mark: latency_by_mark(&samples),
        forecast: forecast(&items, &model, today, FORECAST_DAYS),
        backtest: backtest_report(&history, today, &params),
        familiarity: crate::fam_report::familiarity_report(&session.conn, now).map_err(store)?,
        replay: crate::fam_replay::replay_history(&session.conn, now, &params).map_err(store)?,
        runs: crate::run_history::run_history(&session.conn).map_err(store)?,
        calibration: crate::calibration_report::build_calibration_report(
            &session.conn,
            &rows,
            now,
            offset_minutes,
        )
        .map_err(store)?,
        analytics: Box::new(
            crate::analytics::analytics_of(
                session,
                crate::analytics::History {
                    rows: &rows,
                    events: &events,
                    offset_of,
                    now_ms: now.0,
                },
                &params,
            )
            .map_err(store)?,
        ),
    })
}
