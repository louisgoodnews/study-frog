//! Formatting helpers for the Habits tab: rates, percentages, times and ranges as text.

use super::*;
use crate::view::reports::i18n::{ui_text, ui_text_args};

/// Formats a median answer time in milliseconds as seconds, or says that there are none.
pub(super) fn seconds(ms: Option<u32>) -> String {
    match ms {
        None => ui_text("reports-habits-no-times"),
        Some(m) => {
            let s = format!("{:.1}", f64::from(m) / 1000.0);
            ui_text_args("reports-habits-median-s", &[("s", &s)])
        }
    }
}

/// The recall rate of some reviews as a fraction; zero reviews count as one, so the division is safe.
pub(super) fn rate(reviews: u32, recalled: u32) -> f32 {
    recalled as f32 / reviews.max(1) as f32
}

/// Formats a fraction as a whole percentage, such as 75 %.
pub(super) fn percent(x: f32) -> String {
    let pct = format!("{:.0}", x * 100.0);
    ui_text_args("reports-habits-pct", &[("pct", &pct)])
}

/// A clock window as text: its hours, its recall rate, review count and median answer time.
pub(super) fn window_text(w: &ClockWindow) -> String {
    let end = (u32::from(w.start_hour) + u32::from(w.hours)) % 24;
    let start = format!("{:02}", w.start_hour);
    let end_s = format!("{end:02}");
    let pct = format!("{:.0}", w.retention * 100.0);
    let reviews = w.reviews.to_string();
    let median = seconds(w.median_ms);
    ui_text_args(
        "reports-habits-window",
        &[
            ("start", &start),
            ("end", &end_s),
            ("pct", &pct),
            ("reviews", &reviews),
            ("median", &median),
        ],
    )
}

/// The pace of the first ten minutes as text: recall rate, review count and median answer time.
pub(super) fn pace_text(b: &PaceBucket) -> String {
    let pct = format!("{:.0}", pace_rate(b).unwrap_or(0.0) * 100.0);
    let reviews = b.reviews.to_string();
    let median = seconds(b.median_ms);
    ui_text_args(
        "reports-habits-pace",
        &[("pct", &pct), ("reviews", &reviews), ("median", &median)],
    )
}

/// The label of a pace bucket, such as 5-10 min or items 3-5, open at the end for the last bucket.
pub(super) fn range(b: &PaceBucket, unit: &str) -> String {
    let unit_label = match unit {
        "min" => ui_text("reports-habits-unit-min"),
        "items" => ui_text("reports-habits-unit-items"),
        other => other.to_owned(),
    };
    let from = b.from.to_string();
    match b.to {
        u32::MAX => ui_text_args(
            "reports-habits-range-open",
            &[("from", &from), ("unit", &unit_label)],
        ),
        to if unit == "min" => {
            let to_s = to.to_string();
            ui_text_args(
                "reports-habits-range-min",
                &[("from", &from), ("to", &to_s), ("unit", &unit_label)],
            )
        }
        to => {
            let to_s = (to - 1).to_string();
            ui_text_args(
                "reports-habits-range-items",
                &[("unit", &unit_label), ("from", &from), ("to", &to_s)],
            )
        }
    }
}
