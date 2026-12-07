//! Scope timers: a guard that logs how long its scope took when it is dropped.

use std::time::Instant;

use studyfrog_logging::{debug, trace};

/// A timer that logs its elapsed time at debug level, with the field `elapsed_us`, when it is
/// dropped. Bind it to a named variable (`let _timer = ...`); `let _ = ...` drops it at once.
#[derive(Debug)]
pub struct Timer {
    /// The area of the program that is timed, such as `"ui"`.
    pub area: String,
    /// The name of the timed operation.
    pub name: String,
    /// When the timer started.
    pub start: Instant,
}

/// Starts a timer called `name` for `area`. It logs when it goes out of scope.
#[must_use = "the timer logs when it is dropped; bind it to a named variable"]
pub fn timed(area: &str, name: &str) -> Timer {
    Timer {
        area: area.to_string(),
        name: name.to_string(),
        start: Instant::now(),
    }
}

/// Microseconds since the timer started, saturating at `u64::MAX`.
#[must_use]
pub fn elapsed_us(timer: &Timer) -> u64 {
    u64::try_from(timer.start.elapsed().as_micros()).unwrap_or(u64::MAX)
}

/// Logs a checkpoint named `name` for `area` at trace level.
pub fn checkpoint(area: &str, name: &str) {
    trace!(area, "{name}");
}

/// Logs the elapsed time of `timer` at debug level. Called when the timer is dropped.
pub fn log_elapsed(timer: &Timer) {
    debug!(
        area = timer.area.as_str(),
        elapsed_us = elapsed_us(timer),
        "{}",
        timer.name
    );
}

impl Drop for Timer {
    fn drop(&mut self) {
        log_elapsed(self);
    }
}

#[cfg(test)]
mod tests;
