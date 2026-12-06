//! Re-balancing of an exam's remaining study blocks from today forward.

use std::collections::HashSet;

use studyfrog_core::civil::{Date, date_to_days};
use studyfrog_core::uid::Uid;

use super::{ExamSchedItem, ExamScheduleOutput, build_exam_schedule};
use crate::exam_plan::ExamScheduleBlock;

/// Re-balance remaining exam blocks from `today` forward, preserving completed past blocks and carrying missed items.
pub fn rebalance_exam_schedule(
    existing: &[ExamScheduleBlock],
    items: &[ExamSchedItem],
    today: Date,
    exam_date: Date,
    weeks: u16,
    daily_capacity: usize,
) -> ExamScheduleOutput {
    let today_days = date_to_days(today);
    let item_set: HashSet<Uid> = items.iter().map(|i| i.uid).collect();
    let kept_past: Vec<ExamScheduleBlock> = existing
        .iter()
        .filter(|b| date_to_days(b.date) < today_days)
        .cloned()
        .map(|mut b| {
            b.item_uids.retain(|u| item_set.contains(u));
            b
        })
        .filter(|b| !b.item_uids.is_empty())
        .collect();

    let mut future = build_exam_schedule(items, today, exam_date, weeks, daily_capacity);
    let mut combined = kept_past;
    combined.append(&mut future.blocks);
    ExamScheduleOutput {
        blocks: combined,
        warnings: future.warnings,
    }
}
