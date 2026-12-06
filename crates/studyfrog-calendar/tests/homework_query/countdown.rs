//! The countdown label reads in minutes, hours and days, and says when an item is done.

use studyfrog_calendar::homework::HomeworkStatus;
use studyfrog_calendar::homework_query::countdown;
use studyfrog_core::civil::LocalTime;

use super::{at, hw};

#[test]
fn countdown_reads_in_minutes_hours_and_days() {
    let now = at(10, 12);
    let label = |due: LocalTime, status| {
        let mut item = hw(1, due, status, None);
        item.due = due;
        countdown(&item, now)
    };
    let at_minute = |d: u8, minute: u16| LocalTime { minute, ..at(d, 0) };
    assert_eq!(
        label(at_minute(10, 12 * 60 + 30), HomeworkStatus::NotStarted),
        "due in 30 min"
    );
    assert_eq!(
        label(at_minute(10, 15 * 60), HomeworkStatus::NotStarted),
        "due in 3 h"
    );
    assert_eq!(
        label(at_minute(12, 9 * 60), HomeworkStatus::NotStarted),
        "due in 1 d"
    );
    assert_eq!(
        label(at_minute(9, 9 * 60), HomeworkStatus::NotStarted),
        "overdue by 1 d"
    );
    assert_eq!(
        label(at_minute(9, 9 * 60), HomeworkStatus::Completed),
        "done"
    );
}
