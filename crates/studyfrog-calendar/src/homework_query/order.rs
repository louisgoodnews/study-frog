//! The planner order of homework items: overdue first, then by due time and priority.

use std::cmp::Ordering;

use studyfrog_core::civil::LocalTime;

use super::{HomeworkFilter, Urgency, matches_filter, urgency};
use crate::homework::{HomeworkItem, HomeworkPriority};

/// The filtered items in planner order: overdue first, then by due time, higher priority first on
/// ties.
pub fn planner_order(
    items: &[HomeworkItem],
    filter: &HomeworkFilter,
    now: LocalTime,
) -> Vec<HomeworkItem> {
    let mut out: Vec<HomeworkItem> = items
        .iter()
        .filter(|i| matches_filter(i, filter, now))
        .cloned()
        .collect();
    out.sort_by(|a, b| compare(a, b, now));
    out
}

/// The sort rank of an urgency: lower comes first.
pub(super) fn rank(u: Urgency) -> u8 {
    match u {
        Urgency::Overdue => 0,
        Urgency::DueToday => 1,
        Urgency::Upcoming => 2,
        Urgency::Later => 3,
        Urgency::Completed => 4,
    }
}

/// The planner order of two items: urgency, due time, then priority, then id.
fn compare(a: &HomeworkItem, b: &HomeworkItem, now: LocalTime) -> Ordering {
    rank(urgency(a, now))
        .cmp(&rank(urgency(b, now)))
        .then(a.due.cmp(&b.due))
        .then(priority_rank(b.priority).cmp(&priority_rank(a.priority)))
        .then(a.id.0.cmp(&b.id.0))
}

/// The sort rank of a priority: higher comes first.
fn priority_rank(p: HomeworkPriority) -> u8 {
    match p {
        HomeworkPriority::Low => 0,
        HomeworkPriority::Medium => 1,
        HomeworkPriority::High => 2,
    }
}
