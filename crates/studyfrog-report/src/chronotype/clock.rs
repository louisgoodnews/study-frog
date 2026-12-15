//! Local clock arithmetic: the hour and weekday of a moment under its own UTC offset.

use super::*;

/// A moment shifted to the local wall clock, in milliseconds.
fn local_ms(at_ms: i64, offset_minutes: i32) -> i64 {
    at_ms + i64::from(offset_minutes) * 60_000
}

/// Local hour 0..24 of a moment.
pub fn local_hour(at_ms: i64, offset_minutes: i32) -> usize {
    (local_ms(at_ms, offset_minutes).rem_euclid(MS_PER_DAY) / MS_PER_HOUR) as usize
}

/// Local weekday of a moment, Monday 0 (1970-01-01 was a Thursday).
pub fn local_weekday(at_ms: i64, offset_minutes: i32) -> usize {
    (local_ms(at_ms, offset_minutes).div_euclid(MS_PER_DAY) + 3).rem_euclid(7) as usize
}
