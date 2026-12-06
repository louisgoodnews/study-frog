//! Compares a new side with its baseline and records the ratio, interval, floor and verdict.

use super::bootstrap::bootstrap_ci;
use super::stats::{median, needs_ten_runs, spread};
use super::verdict::{Verdict, verdict_of};
use super::{FLOOR_MIN, SPREAD_FACTOR};

/// Everything a verdict was based on, kept for reporting.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Comparison {
    pub ratio: f64,
    pub ci_low: f64,
    pub ci_high: f64,
    pub base_spread: f64,
    pub floor: f64,
    pub base_runs: usize,
    pub new_runs: usize,
    /// Either side should be repeated to `TEN_RUNS` before the verdict is trusted.
    pub more_runs_needed: bool,
    pub verdict: Verdict,
}

/// Compares a new side against its baseline. Each side is the medians of its runs, in ns.
pub fn compare(base: &[f64], new: &[f64]) -> Result<Comparison, String> {
    if base.is_empty() || new.is_empty() {
        return Err("each side needs at least one run".to_string());
    }
    let ratio = median(new) / median(base);
    let (ci_low, ci_high) = bootstrap_ci(base, new);
    let base_spread = spread(base);
    let floor = FLOOR_MIN.max(SPREAD_FACTOR * base_spread);
    Ok(Comparison {
        ratio,
        ci_low,
        ci_high,
        base_spread,
        floor,
        base_runs: base.len(),
        new_runs: new.len(),
        more_runs_needed: needs_ten_runs(base) || needs_ten_runs(new),
        verdict: verdict_of(ratio, ci_low, ci_high, floor),
    })
}
