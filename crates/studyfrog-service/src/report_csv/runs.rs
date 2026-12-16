//! Run rows of the CSV report: one group of rows for each recent run.

use studyfrog_core::time::UnixMs;
use studyfrog_md::rfc3339::format_rfc3339;

use crate::run_history::{RunSummary, answers_per_minute};

use super::row::row;

/// One group of rows for each run: its state, answers, skips, active seconds and answers per minute.
pub(super) fn run_rows(runs: &[RunSummary]) -> Vec<String> {
    let mut rows = Vec::new();
    for r in runs {
        let when = format_rfc3339(UnixMs(r.started_ms)).unwrap_or_default();
        let subject = format!("{when} {:?} {:?}", r.mode, r.pacing);
        rows.push(row("runs", &subject, "state", &r.state));
        rows.push(row("runs", &subject, "rated", r.rated));
        rows.push(row("runs", &subject, "skipped", r.skipped));
        rows.push(row("runs", &subject, "active_seconds", r.used_ms / 1000));
        if let Some(per_minute) = answers_per_minute(r.rated, r.used_ms) {
            rows.push(row(
                "runs",
                &subject,
                "answers_per_minute",
                format!("{per_minute:.1}"),
            ));
        }
    }
    rows
}
