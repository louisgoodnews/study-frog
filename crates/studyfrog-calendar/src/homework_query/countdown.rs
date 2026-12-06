//! The countdown label of a homework item: how far away its due time is.

use studyfrog_core::civil::{LocalTime, date_to_days};

use crate::homework::{HomeworkItem, HomeworkStatus};

/// How far away the due time is, for a label: "due in 3 h", "overdue by 2 d", or "done".
pub fn countdown(item: &HomeworkItem, now: LocalTime) -> String {
    if item.status == HomeworkStatus::Completed {
        return "done".to_owned();
    }
    let minutes = (date_to_days(item.due.date) - date_to_days(now.date)) * 1440
        + i64::from(item.due.minute)
        - i64::from(now.minute);
    if minutes < 0 {
        format!("overdue by {}", span(-minutes))
    } else {
        format!("due in {}", span(minutes))
    }
}

/// A duration as a short label: minutes, hours or days.
fn span(minutes: i64) -> String {
    if minutes < 60 {
        format!("{minutes} min")
    } else if minutes < 1440 {
        format!("{} h", minutes / 60)
    } else {
        format!("{} d", minutes / 1440)
    }
}
