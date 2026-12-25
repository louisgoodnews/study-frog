//! Part 04 of the `ui-reports` entries of the key registry (EPIC-087).

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-reports` area (part 04).
pub const ENTRIES: &[KeyEntry] = &[
    entry(
        "reports-cmrr-apply-hint",
        "Sets the retention target to the recommended value.",
        "ui-reports",
    ),
    entry("reports-cmrr-the-vault", "the vault", "ui-reports"),
    entry(
        "reports-memory-empty",
        "There are no reviews yet. Rehearse a few items and come back.",
        "ui-reports",
    ),
    entry("reports-retention-day", "{ $n ->", "ui-reports"),
    entry(
        "reports-retention-days-plus",
        "{ $from }+ days",
        "ui-reports",
    ),
    entry(
        "reports-retention-days-range",
        "{ $from }-{ $to } days",
        "ui-reports",
    ),
    entry("reports-retention-heading", "Retention", "ui-reports"),
    entry(
        "reports-retention-desc",
        "How often an item was recalled, by the time since its previous review.",
        "ui-reports",
    ),
    entry(
        "reports-retention-bar-text",
        "{ $percent } % of { $reviews }",
        "ui-reports",
    ),
    entry(
        "reports-latency-stats",
        "median { $p50 }, 90 % under { $p90 }, 95 % under { $p95 } ({ $n } answers)",
        "ui-reports",
    ),
    entry("reports-latency-heading", "Time to answer", "ui-reports"),
    entry(
        "reports-latency-empty",
        "No answer times recorded yet.",
        "ui-reports",
    ),
    entry("reports-latency-not-marked", "not marked", "ui-reports"),
    entry(
        "reports-latency-marked",
        "Marked { $mark }: { $stats }",
        "ui-reports",
    ),
    entry(
        "reports-forecast-no-check",
        "The forecast could not be checked yet.",
        "ui-reports",
    ),
    entry("reports-forecast-high", "high", "ui-reports"),
    entry("reports-forecast-low", "low", "ui-reports"),
    entry(
        "reports-forecast-basis-sim",
        "a simulated history (yours is too short)",
        "ui-reports",
    ),
    entry(
        "reports-forecast-basis-own",
        "your own history",
        "ui-reports",
    ),
    entry(
        "reports-forecast-backtest",
        "Checked on { $basis }: weekly totals were off by { $weekly } %, and the forecast ran { $bias } % { $side } overall.",
        "ui-reports",
    ),
    entry("reports-forecast-heading", "Reviews ahead", "ui-reports"),
    entry(
        "reports-forecast-summary",
        "About { $total } reviews in the next { $days } days.",
        "ui-reports",
    ),
    entry(
        "reports-forecast-week-total",
        "Days { $from }-{ $to }: about { $total }",
        "ui-reports",
    ),
    entry(
        "reports-cal-heading",
        "Metacognitive calibration",
        "ui-reports",
    ),
    entry(
        "reports-cal-basis",
        "Based on { $entries } diary entries across { $reviews } reviews",
        "ui-reports",
    ),
];
