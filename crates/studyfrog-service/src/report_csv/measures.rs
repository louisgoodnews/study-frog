//! Retention and latency rows of the CSV report.

use studyfrog_report::latency::LatencyStats;
use studyfrog_report::retention::{RetentionBucket, retention_rate};

use super::row::row;

/// The label of a retention gap bucket, such as `1 day`, `3-7 days` or `30+ days`.
fn gap_label(b: &RetentionBucket) -> String {
    match (b.from_days, b.to_days) {
        (f, t) if f == t => studyfrog_core::count::counted(f, "day", "days"),
        (f, u32::MAX) => format!("{f}+ days"),
        (f, t) => format!("{f}-{t} days"),
    }
}

/// The retention rows for each gap bucket: reviews, recalled count and the rate when it is known.
pub(super) fn retention_rows(buckets: &[RetentionBucket]) -> Vec<String> {
    let mut rows = Vec::new();
    for b in buckets {
        let subject = gap_label(b);
        rows.push(row("retention", &subject, "reviews", b.reviews));
        rows.push(row("retention", &subject, "recalled", b.recalled));
        if let Some(rate) = retention_rate(b) {
            rows.push(row(
                "retention",
                &subject,
                "retention_rate",
                format!("{rate:.4}"),
            ));
        }
    }
    rows
}

/// The latency rows for all items: sample count and percentiles, or none without samples.
pub(super) fn latency_rows(stats: Option<&LatencyStats>) -> Vec<String> {
    let Some(s) = stats else { return Vec::new() };
    let named = [
        ("samples", s.n as u32),
        ("p50_ms", s.p50),
        ("p90_ms", s.p90),
    ];
    let tail = [("p95_ms", s.p95), ("max_ms", s.max)];
    named
        .iter()
        .chain(&tail)
        .map(|(metric, v)| row("latency", "all items", metric, v))
        .collect()
}
