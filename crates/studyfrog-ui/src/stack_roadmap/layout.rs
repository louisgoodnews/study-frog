//! The layout of the roadmap: the rows and their bars, the time axis they sit on, and the rows in view.

use studyfrog_core::status::Status;
use studyfrog_core::uid::Uid;

/// A row of the roadmap.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoadRow {
    /// Its name.
    pub title: String,
    /// 0 for an item, 1 and more for a stack by depth.
    pub depth: usize,
    /// The item, or `None` for a stack.
    pub uid: Option<Uid>,
    /// The stack's folder, or `None` for an item.
    pub folder: Option<String>,
    /// Its status.
    pub status: Status,
    /// First day of its bar (counted from 1970-01-01).
    pub start: i64,
    /// Last day of its bar, never before `start`.
    pub end: i64,
}

/// The first and last day of `dates`, or `today` alone when there are none.
pub(super) fn span(dates: impl Iterator<Item = (i64, i64)>, today: i64) -> (i64, i64) {
    let (mut lo, mut hi) = (i64::MAX, i64::MIN);
    for (a, b) in dates {
        lo = lo.min(a);
        hi = hi.max(b);
    }
    if lo > hi { (today, today) } else { (lo, hi) }
}

/// The first and last day of the axis: the rows and today, with a margin.
pub fn axis(rows: &[RoadRow], today: i64) -> (i64, i64) {
    let (lo, hi) = span(
        rows.iter()
            .map(|r| (r.start, r.end))
            .chain(std::iter::once((today, today))),
        today,
    );
    (lo - 7, hi + 14)
}

/// Left edge and width in pixels of a bar on an axis that starts at `from`; a bar is at least a day wide.
pub fn bar(row: &RoadRow, from: i64, ppd: f32) -> (f32, f32) {
    (
        (row.start - from) as f32 * ppd,
        ((row.end - row.start + 1) as f32 * ppd).max(ppd.max(4.0)),
    )
}

/// The indices of the rows in view for a scroll offset and viewport height, with one row of slack.
pub fn visible(count: usize, row_height: f32, top: f32, height: f32) -> std::ops::Range<usize> {
    let first = (top / row_height).floor().max(0.0) as usize;
    let last = ((top + height) / row_height).ceil() as usize + 1;
    first.min(count)..last.min(count)
}
