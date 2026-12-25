//! Part 09 of the `ui-reports` entries of the key registry (EPIC-087).

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-reports` area (part 09).
pub const ENTRIES: &[KeyEntry] = &[
    entry("reports-pairs-and", "and", "ui-reports"),
    entry(
        "reports-pairs-colapses",
        "forgotten within a day of each other { $count } time(s)",
        "ui-reports",
    ),
    entry(
        "reports-pairs-similarity",
        "{ $percent } % shared words",
        "ui-reports",
    ),
    entry(
        "reports-pairs-tags",
        "{ $count } shared tag(s)",
        "ui-reports",
    ),
    entry("reports-pairs-linked", "linked", "ui-reports"),
    entry(
        "reports-pairs-drill",
        "Drill { $a } and { $b } together",
        "ui-reports",
    ),
    entry(
        "reports-pairs-drill-hint",
        "Drills these two items together.",
        "ui-reports",
    ),
    entry(
        "reports-pairs-compare",
        "Compare { $a } and { $b } side by side",
        "ui-reports",
    ),
    entry(
        "reports-pairs-compare-hint",
        "Shows these two items next to each other.",
        "ui-reports",
    ),
    entry("reports-runs-passed", "passed", "ui-reports"),
    entry("reports-runs-not-passed", "not passed", "ui-reports"),
    entry("reports-runs-not-graded", "not graded", "ui-reports"),
    entry(
        "reports-runs-exam",
        "{ $percent } % ({ $grade }), { $passed }, { $answered } of { $items } answered",
        "ui-reports",
    ),
    entry("reports-runs-finished", "finished", "ui-reports"),
    entry("reports-runs-stopped", "stopped early", "ui-reports"),
    entry(
        "reports-runs-counts",
        "{ $rated } rated, { $skipped } skipped",
        "ui-reports",
    ),
    entry(
        "reports-runs-line",
        "{ $date }: { $mode }, { $counts }, { $how }; { $pacing }",
        "ui-reports",
    ),
    entry("reports-runs-show", "Show", "ui-reports"),
    entry("reports-runs-mode-all", "All runs", "ui-reports"),
    entry("reports-runs-mode-flip", "Flip (retrieval)", "ui-reports"),
    entry("reports-runs-mode-answer", "Type (retrieval)", "ui-reports"),
    entry("reports-runs-mode-exam", "Exam (retrieval)", "ui-reports"),
    entry(
        "reports-runs-mode-match",
        "Match (recognition)",
        "ui-reports",
    ),
    entry("reports-runs-empty", "No runs to show.", "ui-reports"),
    entry("reports-survival-no-reviews", "no reviews", "ui-reports"),
];
