//! The explorer for one scope and period: the figures, the chart, the rows, the subjects and the history.

use std::collections::HashSet;

use studyfrog_core::time::UnixMs;
use studyfrog_core::uid::Uid;
use studyfrog_report::explore::{ReviewPoint, daily};
use studyfrog_report::latency::flip_samples;
use studyfrog_store::home::item_index;
use studyfrog_store::overview::load_overview;
use studyfrog_store::reports::{load_all_events, load_review_history};

use crate::explore_types::{Explorer, Period, ReviewLine, Scope};
use crate::session::{ServiceError, VaultSession};

use super::by_subject::subject_perfs;
use super::crumbs::crumbs;
use super::items::{items_in, perf_for};
use super::rows::rows_for;

/// Milliseconds in a day.
const MS_PER_DAY: i64 = 86_400_000;
/// Days of the activity chart.
pub const CHART_DAYS: usize = 30;
/// Most review lines listed for one item.
pub const MAX_HISTORY: usize = 100;

/// Compute the explorer for `scope` and `period` at `now`; `offset_minutes` is the local UTC offset.
pub fn explore(
    session: &VaultSession,
    (scope, period): (Scope, Period),
    now: UnixMs,
    offset_minutes: i32,
) -> Result<Explorer, ServiceError> {
    let store = ServiceError::Store;
    let conn = &session.conn;
    let (stacks, index) = (
        load_overview(conn).map_err(store)?.stacks,
        item_index(conn).map_err(store)?,
    );
    let since = match period {
        Period::All => i64::MIN,
        Period::Days(n) => now.0 - i64::from(n) * MS_PER_DAY,
    };
    let reviews: Vec<ReviewPoint> = load_review_history(conn)
        .map_err(store)?
        .into_iter()
        .filter(|r| r.at_ms >= since)
        .map(|r| ReviewPoint {
            item: r.item,
            rating: r.rating,
            at_ms: r.at_ms,
        })
        .collect();
    let samples = flip_samples(&load_all_events(conn).map_err(store)?);
    let items = items_in(&scope, &index);
    let perf = perf_for(&items, &reviews, &samples);
    let uids: HashSet<Uid> = items.iter().map(|i| i.uid).collect();
    let mine: Vec<ReviewPoint> = reviews
        .iter()
        .filter(|r| uids.contains(&r.item))
        .copied()
        .collect();
    let today = (now.0 + i64::from(offset_minutes) * 60_000).div_euclid(MS_PER_DAY);
    let mut history: Vec<ReviewLine> = match scope {
        Scope::Item(_) => mine
            .iter()
            .map(|r| ReviewLine {
                at_ms: r.at_ms,
                rating: studyfrog_core::review::rating_value(r.rating),
            })
            .collect(),
        _ => Vec::new(),
    };
    history.sort_by_key(|l| std::cmp::Reverse(l.at_ms));
    history.truncate(MAX_HISTORY);
    let data = (reviews.as_slice(), samples.as_slice());
    Ok(Explorer {
        crumbs: crumbs(&scope, &stacks, &index),
        chart: daily(&mine, today, CHART_DAYS, offset_minutes),
        rows: rows_for(&scope, &stacks, &index, data),
        subjects: if scope == Scope::Vault {
            subject_perfs(&stacks, &index, data)
        } else {
            Vec::new()
        },
        history,
        perf,
        scope,
    })
}
