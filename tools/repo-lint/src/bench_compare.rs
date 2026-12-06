//! Regression rule for benchmark runs (EPIC-067, docs/guides/BENCHMARKING.md).
//!
//! Input: one run per line, the run's median in nanoseconds (`#` lines and blank lines are skipped).
//! A regression is flagged only when both hold: the bootstrap 95% interval of the new/baseline ratio
//! of medians excludes 1.0 on the slower side, and the effect exceeds max(5%, 3 x the baseline's own
//! run-to-run spread). The 5% floor is provisional (EPIC-067 Decisions). Improvements are the mirror
//! image and are reported, never failed. Standard library only.

mod bootstrap;
mod compare;
mod input;
mod report;
mod stats;
mod verdict;

#[cfg(test)]
mod tests;

pub use input::run;
pub use report::format_line;
pub use verdict::Verdict;

/// Provisional effect-size floor (EPIC-067 Decisions).
pub const FLOOR_MIN: f64 = 0.05;
/// The floor is at least this many times the baseline's run-to-run spread.
pub const SPREAD_FACTOR: f64 = 3.0;
/// A side whose runs spread more than this is repeated up to `TEN_RUNS`.
pub const REPEAT_SPREAD: f64 = 0.05;
/// Runs per side when the spread is above `REPEAT_SPREAD`.
pub const TEN_RUNS: usize = 10;
