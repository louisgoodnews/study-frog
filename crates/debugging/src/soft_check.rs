//! Soft checks: conditions that are logged when they fail, without stopping the program.

use studyfrog_logging::error;

/// Logs `message` at error level for `area` when `condition` is false, and returns `condition`.
/// Unlike `invariant!`, it runs in every build and never panics.
pub fn check(area: &str, condition: bool, message: &str) -> bool {
    if !condition {
        error!(area, "{message}");
    }
    condition
}

#[cfg(test)]
mod tests;
