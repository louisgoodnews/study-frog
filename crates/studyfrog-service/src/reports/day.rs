//! Day arithmetic for the reports: instants become day numbers, and history rows become dated reviews.

use std::collections::HashMap;

use studyfrog_core::uid::Uid;
use studyfrog_report::backtest::DatedReview;
use studyfrog_store::reports::HistoryRow;

/// Milliseconds in one day.
const MS_PER_DAY: i64 = 86_400_000;

/// The day number of an instant in milliseconds, at a UTC offset given in minutes.
pub(super) fn day_of(ms: i64, offset_minutes: i32) -> i64 {
    (ms + i64::from(offset_minutes) * 60_000).div_euclid(MS_PER_DAY)
}

/// Turns the history rows into dated reviews, giving each item a small number of its own.
pub(super) fn dated(rows: &[HistoryRow], offset: i32) -> Vec<DatedReview> {
    let mut ids: HashMap<Uid, u64> = HashMap::new();
    rows.iter()
        .map(|r| {
            let next = ids.len() as u64;
            DatedReview {
                item: *ids.entry(r.item).or_insert(next),
                day: day_of(r.at_ms, offset),
                rating: r.rating,
            }
        })
        .collect()
}
