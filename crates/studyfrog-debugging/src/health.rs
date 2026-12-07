//! Health checks: named checks that pass or fail, each with a reason when it fails.

use serde::Serialize;

/// A named check. `run` returns `Ok` when healthy, and `Err` with the reason when not.
#[derive(Clone, Copy, Debug)]
pub struct Check {
    /// The check's name.
    pub name: &'static str,
    /// Runs the check.
    pub run: fn() -> Result<(), String>,
}

/// The result of one check.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct CheckOutcome {
    /// The check's name.
    pub name: String,
    /// Whether the check passed.
    pub passed: bool,
    /// Why the check failed, when it did.
    pub reason: Option<String>,
}

/// Runs every check, in order.
#[must_use]
pub fn run_checks(checks: &[Check]) -> Vec<CheckOutcome> {
    checks
        .iter()
        .map(|check| match (check.run)() {
            Ok(()) => CheckOutcome {
                name: check.name.to_string(),
                passed: true,
                reason: None,
            },
            Err(reason) => CheckOutcome {
                name: check.name.to_string(),
                passed: false,
                reason: Some(reason),
            },
        })
        .collect()
}

/// Returns true when every outcome passed. An empty list passes.
#[must_use]
pub fn all_passed(outcomes: &[CheckOutcome]) -> bool {
    outcomes.iter().all(|outcome| outcome.passed)
}

#[cfg(test)]
mod tests;
