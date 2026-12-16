//! The clocks of the headless run: the wall clock in milliseconds, and the engine clock built on it.

use std::time::{Instant, SystemTime, UNIX_EPOCH};

use crate::control_engine::Clock;

/// The wall clock in milliseconds since the Unix epoch, or zero when the clock is before it.
pub(super) fn wall_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX))
}

/// The real clock: seconds since `start`, and the wall clock.
pub fn system_clock() -> Clock {
    let start = Instant::now();
    Box::new(move || (start.elapsed().as_secs_f64(), wall_ms()))
}
