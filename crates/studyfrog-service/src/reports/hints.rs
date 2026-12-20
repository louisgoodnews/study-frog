//! The hint part of the reports (STORY-0326): retention with and without an opened hint, the hint use of each stack
//! by week, the items that most often needed a hint beside their familiarity, and the time until a hint was opened.

use std::collections::HashMap;

use studyfrog_core::event::RunEvent;
use studyfrog_core::uid::Uid;
use studyfrog_report::hint_latency::hint_samples;
use studyfrog_report::hint_report::{
    HintPoint, HintRetention, hint_use_by_stack, most_hinted, retention_by_hint,
};
use studyfrog_report::latency::{LatencyStats, latency_stats};
use studyfrog_store::hint_rows::HintRow;

use super::hint_weeks::{HintedWeek, recent_weeks};

/// How many items the most-hinted list shows.
pub const MOST_HINTED_SHOWN: usize = 5;

/// An item that often needed its hint, with its title and familiarity.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HintedItem {
    /// The item.
    pub item: Uid,
    /// Its title.
    pub title: String,
    /// Reviews of the item whose hint was opened.
    pub hinted: u32,
    /// All reviews of the item.
    pub reviews: u32,
    /// Its familiarity in percent, when it has a history.
    pub percent: Option<u8>,
}

/// The hint figures of the reports.
#[derive(Debug, Clone, PartialEq)]
pub struct HintReport {
    /// Reviews whose hint was opened.
    pub hinted: usize,
    /// Retention per interval, with and without an opened hint.
    pub retention: Vec<HintRetention>,
    /// The hint use of each stack in its recent weeks.
    pub weekly: Vec<HintedWeek>,
    /// The items that most often needed a hint.
    pub most_hinted: Vec<HintedItem>,
    /// Time from showing an item to opening its hint, paused time excluded.
    pub opened_after: Option<LatencyStats>,
}

/// The hint report from the reviews, the run events, the titles and the familiarity of each item.
pub(super) fn hint_report(
    rows: &[HintRow],
    events: &[RunEvent],
    titles: &HashMap<Uid, String>,
    stacks: &HashMap<Uid, String>,
    percents: &HashMap<Uid, u8>,
    offset_minutes: i32,
) -> HintReport {
    let points: Vec<HintPoint> = rows
        .iter()
        .map(|r| HintPoint {
            item: r.item,
            stack: r.stack,
            at_ms: r.at_ms,
            rating: r.rating,
            elapsed_days: r.elapsed_days,
            hinted: r.hinted,
        })
        .collect();
    let mut ms: Vec<u32> = hint_samples(events).iter().map(|s| s.ms).collect();
    HintReport {
        hinted: points.iter().filter(|p| p.hinted).count(),
        retention: retention_by_hint(&points),
        weekly: recent_weeks(&hint_use_by_stack(&points, offset_minutes), stacks),
        most_hinted: most_hinted(&points, MOST_HINTED_SHOWN)
            .into_iter()
            .map(|h| HintedItem {
                item: h.item,
                title: titles.get(&h.item).cloned().unwrap_or_default(),
                hinted: h.hinted,
                reviews: h.reviews,
                percent: percents.get(&h.item).copied(),
            })
            .collect(),
        opened_after: latency_stats(&mut ms),
    }
}
