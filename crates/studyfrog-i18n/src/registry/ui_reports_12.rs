//! Part 12 of the `ui-reports` entries of the key registry (EPIC-087).

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-reports` area (part 12).
pub const ENTRIES: &[KeyEntry] = &[
    entry(
        "summary-reason-slow",
        "This took you a long time to read: it may be harder than you rated it.",
        "ui-reports",
    ),
    entry(
        "summary-reason-marked-difficult",
        "You marked this item difficult, so it may be harder than you rated it.",
        "ui-reports",
    ),
    entry(
        "summary-reason-marked-easy",
        "You marked this item easy, and it was rather easy for you.",
        "ui-reports",
    ),
    entry(
        "summary-item-changed-to",
        "Changed to { $rating }.",
        "ui-reports",
    ),
    entry(
        "summary-item-change-button",
        "Change the rating of { $title } to { $rating }",
        "ui-reports",
    ),
    entry(
        "summary-item-change-hint",
        "Changes the rating of this item.",
        "ui-reports",
    ),
    entry(
        "reports-leech-reason-lapses",
        "forgotten again and again",
        "ui-reports",
    ),
    entry(
        "reports-leech-reason-streak",
        "hard or forgotten several times in a row",
        "ui-reports",
    ),
    entry(
        "reports-leech-reason-latency",
        "takes far longer than the stack's other items",
        "ui-reports",
    ),
    entry(
        "reports-leech-reason-stability",
        "many reviews, still a short memory",
        "ui-reports",
    ),
    entry("reports-leech-why", "- { $reasons }", "ui-reports"),
    entry(
        "reports-leech-burden",
        "{ $factor } times the stack's usual time",
        "ui-reports",
    ),
    entry(
        "reports-leech-stability",
        "{ $days } days of stability per review",
        "ui-reports",
    ),
    entry(
        "reports-leech-facts",
        "{ $lapses } lapse(s), { $reviews } review(s), { $streak } hard or forgotten in a row",
        "ui-reports",
    ),
    entry("reports-habits-no-times", "no answer times", "ui-reports"),
    entry("reports-habits-median-s", "median { $s } s", "ui-reports"),
    entry("reports-habits-pct", "{ $pct } %", "ui-reports"),
    entry(
        "reports-habits-window",
        "between { $start }:00 and { $end }:00 ({ $pct } % of { $reviews }, { $median })",
        "ui-reports",
    ),
    entry(
        "reports-habits-pace",
        "{ $pct } % of { $reviews }, { $median }",
        "ui-reports",
    ),
    entry("reports-habits-unit-min", "min", "ui-reports"),
    entry("reports-habits-unit-items", "items", "ui-reports"),
    entry(
        "reports-habits-range-open",
        "{ $from }+ { $unit }",
        "ui-reports",
    ),
    entry(
        "reports-habits-range-min",
        "{ $from }-{ $to } { $unit }",
        "ui-reports",
    ),
    entry(
        "reports-habits-range-items",
        "{ $unit } { $from }-{ $to }",
        "ui-reports",
    ),
    entry("reports-latency-bin-under", "under { $s } s", "ui-reports"),
    entry("reports-latency-bin-more", "{ $s } s or more", "ui-reports"),
    entry(
        "reports-latency-bin-range",
        "{ $from }-{ $to } s",
        "ui-reports",
    ),
    entry("reports-forecast-today", "Today", "ui-reports"),
    entry("reports-forecast-tomorrow", "Tomorrow", "ui-reports"),
    entry("reports-forecast-in-days", "{ $n ->", "ui-reports"),
];
