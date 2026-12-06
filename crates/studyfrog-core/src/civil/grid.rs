//! Month arithmetic and the six-week month view.

use super::{Date, Weekday, add_days, date_new, weekday, weekday_index};

/// `d` moved `months` months forward keeping the day of the month; `None` when that month has no
/// such day (31 January plus one month).
pub fn add_months(d: Date, months: i64) -> Option<Date> {
    let index = i64::from(d.year) * 12 + i64::from(d.month) - 1 + months;
    date_new(
        index.div_euclid(12) as i32,
        (index.rem_euclid(12) + 1) as u8,
        d.day,
    )
}

/// The 42 dates (six weeks) of a month view starting on `week_start`.
pub fn month_grid(year: i32, month: u8, week_start: Weekday) -> [Date; 42] {
    let first = Date {
        year,
        month,
        day: 1,
    };
    let back = (i64::from(weekday_index(weekday(first))) - i64::from(weekday_index(week_start)))
        .rem_euclid(7);
    let start = add_days(first, -back);
    std::array::from_fn(|i| add_days(start, i as i64))
}
