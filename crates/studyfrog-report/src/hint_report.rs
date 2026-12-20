//! Hint use in the reports (STORY-0326): retention with and without an opened hint, the hint-use rate of each stack
//! by week, and the items that most often needed a hint. Pure; the service layer reads the reviews and passes them in.
//! The hinted flag is the reviews' `hinted` column (DEC-0097).

use std::collections::BTreeMap;

use studyfrog_core::review::Rating;
use studyfrog_core::uid::Uid;

use crate::retention::{RetentionBucket, ReviewPoint, retention_curve};

/// Milliseconds in a week, for the weekly rate.
const WEEK_MS: i64 = 7 * 24 * 60 * 60 * 1000;

/// A review with whether its item's hint was opened for that step.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HintPoint {
    /// The item reviewed.
    pub item: Uid,
    /// The stack the review belongs to.
    pub stack: Uid,
    /// When, in Unix milliseconds.
    pub at_ms: i64,
    /// The rating saved.
    pub rating: Rating,
    /// Days since the item's previous review.
    pub elapsed_days: f32,
    /// True when the hint was opened for the step of this review.
    pub hinted: bool,
}

/// The retention of the reviews of one interval, with and without an opened hint.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HintRetention {
    /// Reviews whose hint was not opened.
    pub plain: RetentionBucket,
    /// Reviews whose hint was opened.
    pub hinted: RetentionBucket,
}

/// Retention per interval bucket, split by whether the hint was opened.
pub fn retention_by_hint(points: &[HintPoint]) -> Vec<HintRetention> {
    let plain: Vec<ReviewPoint> = points.iter().filter(|p| !p.hinted).map(point).collect();
    let hinted: Vec<ReviewPoint> = points.iter().filter(|p| p.hinted).map(point).collect();
    retention_curve(&plain)
        .into_iter()
        .zip(retention_curve(&hinted))
        .map(|(plain, hinted)| HintRetention { plain, hinted })
        .collect()
}

/// The reviews of one stack in one week, and how many had their hint opened.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StackWeek {
    /// The stack.
    pub stack: Uid,
    /// Weeks since the Unix epoch, in the user's local time.
    pub week: i64,
    /// Reviews in the week.
    pub reviews: u32,
    /// Of those, the reviews whose hint was opened.
    pub hinted: u32,
}

/// The hint-use rate of each stack by week, oldest week first within each stack.
pub fn hint_use_by_stack(points: &[HintPoint], offset_minutes: i32) -> Vec<StackWeek> {
    let mut counts: BTreeMap<(Uid, i64), (u32, u32)> = BTreeMap::new();
    let shift = i64::from(offset_minutes) * 60_000;
    for p in points {
        let week = (p.at_ms + shift).div_euclid(WEEK_MS);
        let entry = counts.entry((p.stack, week)).or_insert((0, 0));
        entry.0 += 1;
        entry.1 += u32::from(p.hinted);
    }
    counts
        .into_iter()
        .map(|((stack, week), (reviews, hinted))| StackWeek {
            stack,
            week,
            reviews,
            hinted,
        })
        .collect()
}

/// How often one item needed its hint.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ItemHints {
    /// The item.
    pub item: Uid,
    /// Reviews of the item whose hint was opened.
    pub hinted: u32,
    /// All reviews of the item.
    pub reviews: u32,
}

/// The items whose hint was opened most often, most first, at most `top` of them (ties by item).
pub fn most_hinted(points: &[HintPoint], top: usize) -> Vec<ItemHints> {
    let mut counts: BTreeMap<Uid, (u32, u32)> = BTreeMap::new();
    for p in points {
        let entry = counts.entry(p.item).or_insert((0, 0));
        entry.0 += u32::from(p.hinted);
        entry.1 += 1;
    }
    let mut items: Vec<ItemHints> = counts
        .into_iter()
        .filter(|(_, (hinted, _))| *hinted > 0)
        .map(|(item, (hinted, reviews))| ItemHints {
            item,
            hinted,
            reviews,
        })
        .collect();
    items.sort_by(|a, b| b.hinted.cmp(&a.hinted).then(a.item.cmp(&b.item)));
    items.truncate(top);
    items
}

/// A review reduced to what retention needs.
fn point(p: &HintPoint) -> ReviewPoint {
    ReviewPoint {
        rating: p.rating,
        elapsed_days: p.elapsed_days,
    }
}
