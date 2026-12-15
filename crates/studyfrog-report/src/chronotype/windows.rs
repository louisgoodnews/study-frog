//! Two-hour windows over the day: their recall, their median answer time and whether two overlap.

use super::*;

/// The median answer time of a window, approximated by the mean of its hourly medians weighted by
/// their answers.
fn window_median(hours: &[&ClockBucket]) -> Option<u32> {
    let (sum, n) = hours.iter().fold((0_u64, 0_u64), |(s, n), b| {
        let k = u64::from(b.answers);
        (s + u64::from(b.median_ms.unwrap_or(0)) * k, n + k)
    });
    (n > 0).then(|| (sum / n) as u32)
}

/// The window starting at `start`, or none when one of its hours has too few reviews.
pub(super) fn window(hours: &[ClockBucket], start: usize, min: u32) -> Option<ClockWindow> {
    let parts: Vec<&ClockBucket> = (0..WINDOW_HOURS)
        .map(|k| &hours[(start + k) % 24])
        .collect();
    if parts.iter().any(|b| b.reviews < min) {
        return None;
    }
    let (reviews, recalled) = parts
        .iter()
        .fold((0, 0), |(n, r), b| (n + b.reviews, r + b.recalled));
    Some(ClockWindow {
        start_hour: start as u8,
        hours: WINDOW_HOURS as u8,
        retention: rate(reviews, recalled),
        median_ms: window_median(&parts),
        reviews,
    })
}

/// Whether two windows share an hour.
pub(super) fn overlaps(a: &ClockWindow, b: &ClockWindow) -> bool {
    let d = (i32::from(a.start_hour) - i32::from(b.start_hour)).rem_euclid(24);
    d < i32::from(a.hours) || 24 - d < i32::from(b.hours)
}
