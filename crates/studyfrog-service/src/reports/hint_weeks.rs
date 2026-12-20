//! The hint use of each stack in its recent weeks, labelled with the stack's title for the reports (STORY-0326).

use std::collections::HashMap;

use studyfrog_core::uid::Uid;
use studyfrog_report::hint_report::StackWeek;

/// How many weeks, the latest included, the reports show for each stack.
pub const RECENT_WEEKS: i64 = 4;

/// One stack's reviews, and how many had their hint opened, in one of the recent weeks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HintedWeek {
    /// The stack's title.
    pub stack: String,
    /// Weeks before the latest week with reviews (0 for the latest).
    pub weeks_ago: i64,
    /// Reviews in the week.
    pub reviews: u32,
    /// Of those, the reviews whose hint was opened.
    pub hinted: u32,
}

/// The recent weeks of every stack, grouped by stack title and the latest week first.
pub(super) fn recent_weeks(weekly: &[StackWeek], titles: &HashMap<Uid, String>) -> Vec<HintedWeek> {
    let Some(latest) = weekly.iter().map(|w| w.week).max() else {
        return Vec::new();
    };
    let mut out: Vec<HintedWeek> = weekly
        .iter()
        .filter(|w| latest - w.week < RECENT_WEEKS)
        .map(|w| HintedWeek {
            stack: titles.get(&w.stack).cloned().unwrap_or_default(),
            weeks_ago: latest - w.week,
            reviews: w.reviews,
            hinted: w.hinted,
        })
        .collect();
    out.sort_by(|a, b| a.stack.cmp(&b.stack).then(a.weeks_ago.cmp(&b.weeks_ago)));
    out
}
