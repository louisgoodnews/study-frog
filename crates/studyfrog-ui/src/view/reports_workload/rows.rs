//! The rows of the forecast: the days each row covers, its label and its figures.

use super::*;
use crate::view::help::{tr, tr_args, tr_count_args};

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
        (0, 1) => tr("reports-forecast-today"),
        (1, 1) => tr("reports-forecast-tomorrow"),
        (d, 1) => tr_count_args("reports-forecast-in-days", "n", d, &[]),
        (f, _) => {
            let from_s = f.to_string();
            let to_s = (to - 1).to_string();
            tr_args(
                "reports-forecast-days-range",
                &[("from", &from_s), ("to", &to_s)],
            )
        }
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
    let unit = tr(if minutes {
        "reports-habits-unit-min"
    } else {
        "reports-forecast-unit-reviews"
    });
    let value_s = format!("{value:.0}");
    let new_s = format!("{:.0}", sum(d, |x| x.new));
    let learning_s = format!("{:.0}", sum(d, |x| x.learning));
    let young_s = format!("{:.0}", sum(d, |x| x.young));
    let mature_s = format!("{:.0}", sum(d, |x| x.mature));
    let typical_s = format!("{typical:.0}");
    let low_s = format!("{low:.0}");
    let high_s = format!("{high:.0}");
    DetailRow {
        label: label(from, to),
        fraction: if most > 0.0 { value / most } else { 0.0 },
        value: tr_args(
            "reports-forecast-value",
            &[("value", &value_s), ("unit", &unit)],
        ),
        detail: tr_args(
            "reports-forecast-detail",
            &[
                ("new", &new_s),
                ("learning", &learning_s),
                ("young", &young_s),
                ("mature", &mature_s),
                ("typical", &typical_s),
                ("low", &low_s),
                ("high", &high_s),
                ("unit", &unit),
            ],
        ),
    }
}
