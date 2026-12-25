//! Part 06 of the `ui-reports` entries of the key registry (EPIC-087).

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-reports` area (part 06).
pub const ENTRIES: &[KeyEntry] = &[
    entry(
        "reports-cog-cal-underrate",
        "You answer in time more often than you rate them Easy. You may be under-rating your recall.",
        "ui-reports",
    ),
    entry(
        "reports-cog-cal-agree",
        "Your ratings and your timing agree closely.",
        "ui-reports",
    ),
    entry("reports-cog-unit-week", "week", "ui-reports"),
    entry("reports-cog-end-label", "{ $unit } { $x }", "ui-reports"),
    entry(
        "reports-cog-velocity-heading",
        "Learning velocity",
        "ui-reports",
    ),
    entry(
        "reports-cog-velocity-value",
        "{ $v } passing answers per minute of answering.",
        "ui-reports",
    ),
    entry(
        "reports-cog-velocity-empty",
        "Needs more timed answers to measure.",
        "ui-reports",
    ),
    entry("reports-cog-per-min", "{ $top } per min", "ui-reports"),
    entry(
        "reports-cog-min-answering",
        "{ $minutes } min answering",
        "ui-reports",
    ),
    entry(
        "reports-cog-semantic-heading",
        "Semantic accuracy over time",
        "ui-reports",
    ),
    entry(
        "reports-cog-semantic-empty",
        "Not shown yet: no answer has a semantic score. A typed answer that is judged records one; flip-mode answers have nothing to score.",
        "ui-reports",
    ),
    entry(
        "reports-cog-semantic-count",
        "{ $count } judged answers.",
        "ui-reports",
    ),
    entry("reports-cog-answer-x", "answer { $n }", "ui-reports"),
    entry(
        "reports-cog-weekly-pass-heading",
        "Share of answers that passed, cumulative by week",
        "ui-reports",
    ),
    entry(
        "reports-cog-consolidation-heading",
        "Days between passing reviews, by week (consolidation)",
        "ui-reports",
    ),
    entry(
        "reports-cog-consolidation-empty",
        "No passing reviews with a gap yet.",
        "ui-reports",
    ),
    entry("reports-cog-days-top", "{ $top } days", "ui-reports"),
    entry(
        "reports-cog-times-heading",
        "Answer times, in bins of 2 seconds",
        "ui-reports",
    ),
    entry(
        "reports-cog-times-empty",
        "No timed answers yet.",
        "ui-reports",
    ),
    entry(
        "reports-cog-scatter-heading",
        "Answer time against the length of the words",
        "ui-reports",
    ),
    entry(
        "reports-cog-difficulty-heading",
        "Estimated difficulty by item (1 easy to 10 hard)",
        "ui-reports",
    ),
    entry(
        "reports-cog-difficulty-empty",
        "No item has timed answers yet. Each timed rating records one.",
        "ui-reports",
    ),
    entry(
        "reports-cog-item-unindexed",
        "(item no longer indexed)",
        "ui-reports",
    ),
    entry(
        "reports-cog-item-in",
        "{ $title } in { $folder }",
        "ui-reports",
    ),
    entry("reports-cog-answers-count", "{ $n ->", "ui-reports"),
];
