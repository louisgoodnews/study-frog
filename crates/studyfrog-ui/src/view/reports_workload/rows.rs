//! The rows of the forecast: the days each row covers, its label and its figures.

use super::*;

/// Days grouped into one row: one for the first week of 30 days, then weeks, then four weeks for a year.
pub(super) fn rows_of(days: usize) -> Vec<(usize, usize)> {
    let step = if days > 90 { 28 } else { 7 };
    let mut out: Vec<(usize, usize)> = Vec::new();
    if days <= 30 {
        out.extend((0..7.min(days)).map(|d| (d, d + 1)));
    }
    let mut from = if days <= 30 { 7 } else { 0 };
    while from < days {
        out.push((from, (from + step).min(days)));
        from += step;
    }
    out
}

/// The label of a row of days: Today, Tomorrow, In N days, or a range of days.
fn label(from: usize, to: usize) -> String {
    match (from, to - from) {
        (0, 1) => "Today".to_owned(),
        (1, 1) => "Tomorrow".to_owned(),
        (d, 1) => format!("In {d} days"),
        (f, _) => format!("Days {f}-{}", to - 1),
    }
}

/// The sum of one field over a slice of days.
pub(super) fn sum(days: &[DayLoad], f: fn(&DayLoad) -> f32) -> f32 {
    days.iter().map(f).sum()
}

/// One detail row of the forecast: the load of a span of days, its breakdown and its typical range.
pub(super) fn row(days: &[DayLoad], from: usize, to: usize, minutes: bool, most: f32) -> DetailRow {
    let d = &days[from..to];
    let (value, typical, low, high) = if minutes {
        (
            sum(d, |x| x.minutes),
            sum(d, |x| x.minutes),
            sum(d, |x| x.minutes_p10),
            sum(d, |x| x.minutes_p90),
        )
    } else {
        let p50 = sum(d, |x| x.p50);
        (
            sum(d, load_total),
            p50,
            sum(d, |x| x.p10),
            sum(d, |x| x.p90),
        )
    };
    let unit = if minutes { "min" } else { "reviews" };
    DetailRow {
        label: label(from, to),
        fraction: if most > 0.0 { value / most } else { 0.0 },
        value: format!("{value:.0} {unit}"),
        detail: format!(
            "new {:.0}, learning {:.0}, young {:.0}, mature {:.0}; typical {typical:.0}, {low:.0} to {high:.0} {unit} in a low or busy future",
            sum(d, |x| x.new),
            sum(d, |x| x.learning),
            sum(d, |x| x.young),
            sum(d, |x| x.mature)
        ),
    }
}
