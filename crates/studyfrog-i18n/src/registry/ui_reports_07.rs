//! Part 07 of the `ui-reports` entries of the key registry (EPIC-087).

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-reports` area (part 07).
pub const ENTRIES: &[KeyEntry] = &[
    entry(
        "reports-cog-difficulty-item",
        "{ $item }: from { $answers }",
        "ui-reports",
    ),
    entry(
        "reports-cog-schedule-heading",
        "Adaptive schedule against the fixed one (second review)",
        "ui-reports",
    ),
    entry(
        "reports-cog-schedule-empty",
        "No item has a second review yet, so there is nothing to compare.",
        "ui-reports",
    ),
    entry(
        "reports-cog-schedule-interval",
        "{ $items } items. Interval: fixed prior { $fixed } days, calibrated start { $calibrated } days ({ $differ } of { $total } differ).",
        "ui-reports",
    ),
    entry(
        "reports-cog-schedule-stability",
        "Stability: fixed prior { $fixed } days, calibrated start { $calibrated } days.",
        "ui-reports",
    ),
    entry(
        "reports-cog-schedule-note",
        "The first review is the same under both, since its stability depends on the rating only. The starting difficulty shapes the later reviews.",
        "ui-reports",
    ),
    entry(
        "reports-fam-spread-heading",
        "How well you know your items",
        "ui-reports",
    ),
    entry("reports-fam-item-count", "{ $n } item(s)", "ui-reports"),
    entry(
        "reports-fam-unscored",
        "{ $n } item(s) have no history yet.",
        "ui-reports",
    ),
    entry("reports-fam-no-history", "no history", "ui-reports"),
    entry(
        "reports-fam-group-line",
        "{ $name }: { $value } ({ $items } item(s))",
        "ui-reports",
    ),
    entry("reports-fam-by-stack", "By stack", "ui-reports"),
    entry("reports-weekday-0", "Monday", "ui-reports"),
    entry("reports-weekday-1", "Tuesday", "ui-reports"),
    entry("reports-weekday-2", "Wednesday", "ui-reports"),
    entry("reports-weekday-3", "Thursday", "ui-reports"),
    entry("reports-weekday-4", "Friday", "ui-reports"),
    entry("reports-weekday-5", "Saturday", "ui-reports"),
    entry("reports-weekday-6", "Sunday", "ui-reports"),
    entry(
        "reports-habits-detail",
        "of { $reviews }, { $median }",
        "ui-reports",
    ),
    entry(
        "reports-habits-detail-p90",
        "of { $reviews }, { $median }, 90 % under { $p90 } s",
        "ui-reports",
    ),
    entry(
        "reports-habits-threshold",
        "Reviews an hour needs before it is recommended:",
        "ui-reports",
    ),
    entry(
        "reports-habits-clock-heading",
        "When you remember best",
        "ui-reports",
    ),
    entry(
        "reports-habits-clock-desc",
        "Recall and time to answer by the local hour of the review.",
        "ui-reports",
    ),
    entry(
        "reports-habits-peak",
        "Your recall is highest { $window }.",
        "ui-reports",
    ),
];
