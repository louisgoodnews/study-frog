//! Timing of named operations.

use std::time::{Duration, Instant};

use studyfrog_logging::{debug, debug_span};

/// Runs `operation` inside a debug span named `timed` that carries the operation's name, logs how
/// long it took at debug level, and returns its result. Events inside the operation are grouped
/// under the span.
pub fn time_it<T>(name: &str, operation: impl FnOnce() -> T) -> T {
    let span = debug_span!("timed", operation = name);
    let _entered = span.enter();
    let start = Instant::now();
    let result = operation();
    let elapsed = start.elapsed();
    debug!(operation = name, "{}", format_timing(name, elapsed));
    result
}

/// Formats a duration for people, in milliseconds with three decimals: `name took 1.500 ms`.
#[must_use]
pub fn format_timing(name: &str, elapsed: Duration) -> String {
    format!("{name} took {:.3} ms", elapsed.as_secs_f64() * 1000.0)
}

#[cfg(test)]
mod tests;
