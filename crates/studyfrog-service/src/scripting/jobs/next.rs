//! The next run of a job: the first minute a cron schedule fires after a given time, and how it is shown.

use studyfrog_core::civil::{LocalTime, add_days, format_date};

use crate::scripting::cron::{Cron, cron_matches};

/// The highest number of minutes looked at for a next run: one year.
const LOOK_AHEAD_MINUTES: u32 = 366 * 24 * 60;

/// The first minute after `from` at which `c` fires, looking at most a year ahead.
pub fn next_run(c: &Cron, from: LocalTime) -> Option<LocalTime> {
    let mut t = from;
    for _ in 0..LOOK_AHEAD_MINUTES {
        t = advance_minute(t);
        if cron_matches(c, t) {
            return Some(t);
        }
    }
    None
}

/// The local time one minute later, rolling over to the next day at midnight.
fn advance_minute(t: LocalTime) -> LocalTime {
    if t.minute + 1 >= 24 * 60 {
        LocalTime {
            date: add_days(t.date, 1),
            minute: 0,
        }
    } else {
        LocalTime {
            date: t.date,
            minute: t.minute + 1,
        }
    }
}

/// `2027-03-01 08:00`.
pub fn format_when(t: LocalTime) -> String {
    format!(
        "{} {:02}:{:02}",
        format_date(t.date),
        t.minute / 60,
        t.minute % 60
    )
}
