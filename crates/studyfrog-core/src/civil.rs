//! Civil (calendar) dates and local time, as plain data and pure functions. No time zone database:
//! callers supply the UTC offset in minutes, so daylight saving is the edge's concern.
//! Algorithms are Hinnant's `days_from_civil` / `civil_from_days` (proleptic Gregorian).

use crate::time::UnixMs;

mod days;
mod grid;
mod text;

pub use days::{civil_from_days, days_from_civil, days_in_month};
pub use grid::{add_months, month_grid};
pub use text::{format_date, format_minute, parse_date, parse_minute};

/// Milliseconds in one minute, for working with UTC offsets given in minutes.
const MS_PER_MINUTE: i64 = 60_000;
/// Milliseconds in one day, for converting between timestamps and civil dates.
const MS_PER_DAY: i64 = 86_400_000;

/// A calendar date.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    /// Year (astronomical: year 1 BC is 0).
    pub year: i32,
    /// Month, 1 to 12.
    pub month: u8,
    /// Day of the month, 1 to 31.
    pub day: u8,
}

/// Day of the week, Monday first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Weekday {
    /// Monday.
    Mon,
    /// Tuesday.
    Tue,
    /// Wednesday.
    Wed,
    /// Thursday.
    Thu,
    /// Friday.
    Fri,
    /// Saturday.
    Sat,
    /// Sunday.
    Sun,
}

/// All weekdays, Monday first.
pub const WEEKDAYS: [Weekday; 7] = [
    Weekday::Mon,
    Weekday::Tue,
    Weekday::Wed,
    Weekday::Thu,
    Weekday::Fri,
    Weekday::Sat,
    Weekday::Sun,
];

/// Position of a weekday, Monday = 0.
pub fn weekday_index(w: Weekday) -> u8 {
    w as u8
}

/// A validated date, or `None` (month 13, 30 February, ...).
pub fn date_new(year: i32, month: u8, day: u8) -> Option<Date> {
    let ok = (1..=12).contains(&month)
        && day >= 1
        && i64::from(day) <= days_in_month(i64::from(year), i64::from(month));
    ok.then_some(Date { year, month, day })
}

/// Days since 1970-01-01.
pub fn date_to_days(d: Date) -> i64 {
    days_from_civil(i64::from(d.year), i64::from(d.month), i64::from(d.day))
}

/// The date `days` days after 1970-01-01.
pub fn date_from_days(days: i64) -> Date {
    let (y, m, d) = civil_from_days(days);
    Date {
        year: y as i32,
        month: m as u8,
        day: d as u8,
    }
}

/// The date `n` days after (or before, when negative) `d`.
pub fn add_days(d: Date, n: i64) -> Date {
    date_from_days(date_to_days(d) + n)
}

/// Days from `a` to `b` (negative when `b` is earlier).
pub fn days_between(a: Date, b: Date) -> i64 {
    date_to_days(b) - date_to_days(a)
}

/// The weekday of a date.
pub fn weekday(d: Date) -> Weekday {
    // 1970-01-01 was a Thursday.
    WEEKDAYS[(date_to_days(d) + 3).rem_euclid(7) as usize]
}

/// A wall-clock minute of the day (0 to 1439) on a date.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LocalTime {
    /// The date.
    pub date: Date,
    /// Minutes since local midnight.
    pub minute: u16,
}

/// The UTC instant of a local date-time, given the local UTC offset in minutes (east positive).
pub fn local_to_utc(t: LocalTime, offset_minutes: i32) -> UnixMs {
    let local_ms = date_to_days(t.date) * MS_PER_DAY + i64::from(t.minute) * MS_PER_MINUTE;
    UnixMs(local_ms - i64::from(offset_minutes) * MS_PER_MINUTE)
}

/// The local date-time of a UTC instant, given the local UTC offset in minutes (east positive).
pub fn utc_to_local(at: UnixMs, offset_minutes: i32) -> LocalTime {
    let local_ms = at.0 + i64::from(offset_minutes) * MS_PER_MINUTE;
    let days = local_ms.div_euclid(MS_PER_DAY);
    let minute = (local_ms.rem_euclid(MS_PER_DAY) / MS_PER_MINUTE) as u16;
    LocalTime {
        date: date_from_days(days),
        minute,
    }
}
