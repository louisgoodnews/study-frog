//! The exam or deadline that matters for an item's stack, and how many days away the nearest one is.

use rusqlite::Connection;
use studyfrog_calendar::session::EventKind;
use studyfrog_core::civil::{Date, date_from_days, date_to_days, days_between};
use studyfrog_core::time::UnixMs;
use studyfrog_core::uid::Uid;
use studyfrog_store::error::StoreError;
use studyfrog_store::sessions::load_sessions;
use studyfrog_store::settings::ItemHome;

/// Milliseconds in one day, used to turn Unix times into whole days.
pub(super) const DAY_MS: i64 = 86_400_000;

/// The dates of the exams and deadlines of the item's stack and of the stacks above it.
fn deadline_dates(conn: &Connection, home: Option<&ItemHome>) -> Result<Vec<Date>, StoreError> {
    let Some(home) = home else {
        return Ok(Vec::new());
    };
    let folders = studyfrog_store::overview::stack_folders(conn)?;
    let folder_of = |uid: Uid| {
        folders
            .iter()
            .find(|(u, _)| *u == uid)
            .map(|(_, f)| f.as_str())
    };
    let own = folder_of(home.stack).map(str::to_owned);
    let above = |uid: Uid| match (folder_of(uid), own.as_deref()) {
        (Some(f), Some(own)) => own == f || own.starts_with(&format!("{f}/")),
        _ => false,
    };
    Ok(load_sessions(conn)?
        .into_iter()
        .filter(|s| matches!(s.kind, EventKind::Exam | EventKind::Deadline))
        .filter(|s| s.stack.is_some_and(above))
        .map(|s| s.start.date)
        .collect())
}

/// The exam or deadline that matters on `today` among `days`: the nearest one still ahead, else the latest one that has passed.
pub(crate) fn pick_exam(days: &[i64], today: i64) -> Option<i64> {
    let ahead = days.iter().filter(|d| **d >= today).min();
    ahead.or_else(|| days.iter().max()).copied()
}

/// The exam or deadline that matters at `now` for the item's stack.
pub(super) fn exam_date(
    conn: &Connection,
    home: Option<&ItemHome>,
    now: UnixMs,
) -> Result<Option<UnixMs>, StoreError> {
    let days: Vec<i64> = deadline_dates(conn, home)?
        .into_iter()
        .map(date_to_days)
        .collect();
    Ok(pick_exam(&days, now.0.div_euclid(DAY_MS)).map(|d| UnixMs(d * DAY_MS)))
}

/// Days until the nearest exam or deadline of the item's stack or a stack above it; `None` when there is none ahead.
pub(super) fn days_to_deadline(
    conn: &Connection,
    home: Option<&ItemHome>,
    now: UnixMs,
) -> Result<Option<u32>, StoreError> {
    let today = date_from_days(now.0.div_euclid(DAY_MS));
    let nearest = deadline_dates(conn, home)?
        .into_iter()
        .map(|d| days_between(today, d))
        .filter(|d| *d >= 0)
        .min();
    Ok(nearest.map(|d| d as u32))
}
