//! Part 03 of the `ui-reports` entries of the key registry (EPIC-087).

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-reports` area (part 03).
pub const ENTRIES: &[KeyEntry] = &[
    entry(
        "reports-exp-row-reviews",
        "{ $reviews } reviews",
        "ui-reports",
    ),
    entry(
        "reports-exp-row-good",
        "{ $percent } good or easy",
        "ui-reports",
    ),
    entry("reports-exp-row-median", "median { $time }", "ui-reports"),
    entry("reports-exp-tile-reviews", "Reviews", "ui-reports"),
    entry("reports-exp-tile-items", "Items reviewed", "ui-reports"),
    entry("reports-exp-tile-good", "Good or easy", "ui-reports"),
    entry(
        "reports-exp-tile-median",
        "Median time to answer",
        "ui-reports",
    ),
    entry("reports-exp-tile-time", "Time answering", "ui-reports"),
    entry("reports-exp-tile-last", "Last review", "ui-reports"),
    entry(
        "reports-exp-ratings-heading",
        "How the reviews were rated",
        "ui-reports",
    ),
    entry(
        "reports-exp-rating-bar",
        "{ $name }: { $count }",
        "ui-reports",
    ),
    entry("reports-exp-last-30", "Last 30 days", "ui-reports"),
    entry(
        "reports-exp-chart-a11y",
        "{ $total } reviews on { $active } of the last { $days } days",
        "ui-reports",
    ),
    entry(
        "reports-exp-chart-caption",
        "{ $total } reviews on { $active } days; green: good or easy",
        "ui-reports",
    ),
    entry("reports-cmrr-recommended", "recommended", "ui-reports"),
    entry("reports-cmrr-least-work", "least work", "ui-reports"),
    entry("reports-cmrr-now", "now", "ui-reports"),
    entry("reports-cmrr-min-day", "{ $minutes } min/day", "ui-reports"),
    entry(
        "reports-cmrr-detail",
        "{ $reviews } reviews a day, { $memorized } cards remembered ({ $percent } %), { $efficiency } per minute",
        "ui-reports",
    ),
    entry(
        "reports-cmrr-intro",
        "Each desired retention simulated over { $days } days with your cards, ratings and pace: the time a day it costs and how much you would remember.",
        "ui-reports",
    ),
    entry(
        "reports-cmrr-empty",
        "Nothing to simulate yet: there are no cards with a history.",
        "ui-reports",
    ),
    entry(
        "reports-cmrr-floor-above",
        "Below { $least } forgetting adds more relearning than it saves.",
        "ui-reports",
    ),
    entry(
        "reports-cmrr-floor-lowest",
        "Down to { $lowest } a lower target still saves time here, at the cost of remembering less.",
        "ui-reports",
    ),
    entry(
        "reports-cmrr-recommended-line",
        "Recommended for { $name }: { $best }, the most cards remembered per minute of study (now { $current }). { $floor }",
        "ui-reports",
    ),
    entry(
        "reports-cmrr-apply",
        "Apply recommended retention { $best } to { $name }",
        "ui-reports",
    ),
];
