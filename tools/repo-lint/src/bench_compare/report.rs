//! Human-readable output: the verdict label and the one-line summary of a comparison.

use super::compare::Comparison;
use super::verdict::Verdict;

/// Lower-case name of a verdict, as printed in the summary line.
pub fn verdict_label(v: Verdict) -> &'static str {
    match v {
        Verdict::Regression => "regression",
        Verdict::Improvement => "improvement",
        Verdict::NoChange => "no-change",
    }
}

/// One line for humans and for the release notes.
pub fn format_line(c: &Comparison) -> String {
    format!(
        "verdict={} ratio={:.3} ci95=[{:.3},{:.3}] effect={:+.1}% floor={:.1}% base_spread={:.1}% runs={}/{} more_runs_needed={}",
        verdict_label(c.verdict),
        c.ratio,
        c.ci_low,
        c.ci_high,
        (c.ratio - 1.0) * 100.0,
        c.floor * 100.0,
        c.base_spread * 100.0,
        c.base_runs,
        c.new_runs,
        if c.more_runs_needed { "yes" } else { "no" },
    )
}
