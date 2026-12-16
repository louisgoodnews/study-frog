//! Formatting helpers for the Habits tab: rates, percentages, times and ranges as text.

use super::*;

/// Formats a median answer time in milliseconds as seconds, or says that there are none.
pub(super) fn seconds(ms: Option<u32>) -> String {
    ms.map_or("no answer times".to_owned(), |m| {
        format!("median {:.1} s", f64::from(m) / 1000.0)
    })
}

/// The recall rate of some reviews as a fraction; zero reviews count as one, so the division is safe.
pub(super) fn rate(reviews: u32, recalled: u32) -> f32 {
    recalled as f32 / reviews.max(1) as f32
}

/// Formats a fraction as a whole percentage, such as 75 %.
pub(super) fn percent(x: f32) -> String {
    format!("{:.0} %", x * 100.0)
}

/// A clock window as text: its hours, its recall rate, review count and median answer time.
pub(super) fn window_text(w: &ClockWindow) -> String {
    let end = (u32::from(w.start_hour) + u32::from(w.hours)) % 24;
    format!(
        "between {:02}:00 and {end:02}:00 ({:.0} % of {}, {})",
        w.start_hour,
        w.retention * 100.0,
        w.reviews,
        seconds(w.median_ms)
    )
}

/// The pace of the first ten minutes as text: recall rate, review count and median answer time.
pub(super) fn pace_text(b: &PaceBucket) -> String {
    format!(
        "{:.0} % of {}, {}",
        pace_rate(b).unwrap_or(0.0) * 100.0,
        b.reviews,
        seconds(b.median_ms)
    )
}

/// The label of a pace bucket, such as 5-10 min or items 3-5, open at the end for the last bucket.
pub(super) fn range(b: &PaceBucket, unit: &str) -> String {
    match b.to {
        u32::MAX => format!("{}+ {unit}", b.from),
        to if unit == "min" => format!("{}-{to} {unit}", b.from),
        to => format!("{unit} {}-{}", b.from, to - 1),
    }
}
