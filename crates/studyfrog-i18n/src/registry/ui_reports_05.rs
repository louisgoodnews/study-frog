//! Part 05 of the `ui-reports` entries of the key registry (EPIC-087).

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-reports` area (part 05).
pub const ENTRIES: &[KeyEntry] = &[
    entry(
        "reports-cal-empty",
        "No diary entries with self-assessment ratings yet. Record reflections after rehearsal runs to track calibration.",
        "ui-reports",
    ),
    entry(
        "reports-cal-self-rated",
        "Self-rated performance",
        "ui-reports",
    ),
    entry("reports-cal-accuracy", "Measured accuracy", "ui-reports"),
    entry(
        "reports-cal-familiarity",
        "Average familiarity",
        "ui-reports",
    ),
    entry("reports-cal-score", "Calibration score", "ui-reports"),
    entry("reports-cal-assessment", "Assessment:", "ui-reports"),
    entry("reports-cal-gap-paren", "(gap { $gap } %)", "ui-reports"),
    entry(
        "reports-cal-timeline-heading",
        "Performance over time",
        "ui-reports",
    ),
    entry(
        "reports-cal-timeline-desc",
        "Self-rated grasp alongside measured accuracy and familiarity for each day.",
        "ui-reports",
    ),
    entry(
        "reports-cal-timeline-empty",
        "No timeline data recorded yet.",
        "ui-reports",
    ),
    entry(
        "reports-cal-day-counts",
        "{ $reviews } reviews, { $entries } entries",
        "ui-reports",
    ),
    entry("reports-cal-bar-self", "Self-rating:", "ui-reports"),
    entry("reports-cal-bar-self-none", "Self-rating: –", "ui-reports"),
    entry("reports-cal-bar-accuracy", "Accuracy:", "ui-reports"),
    entry("reports-cal-bar-accuracy-none", "Accuracy: –", "ui-reports"),
    entry("reports-cal-bar-familiarity", "Familiarity:", "ui-reports"),
    entry("reports-cal-overconfident", "overconfident", "ui-reports"),
    entry("reports-cal-underconfident", "underconfident", "ui-reports"),
    entry(
        "reports-cal-well-calibrated",
        "well calibrated",
        "ui-reports",
    ),
    entry(
        "reports-cal-day-gap",
        "Gap: { $gap } % ({ $side })",
        "ui-reports",
    ),
    entry(
        "reports-cog-summary",
        "{ $answers } reviews in the history, { $timed } with answer timing.",
        "ui-reports",
    ),
    entry(
        "reports-cog-cal-empty",
        "Answer times are needed to compare your ratings with your timing.",
        "ui-reports",
    ),
    entry("reports-cog-rated-easy", "Rated Easy", "ui-reports"),
    entry("reports-cog-in-time", "Answered in time", "ui-reports"),
    entry(
        "reports-cog-cal-generous",
        "You rate answers Easy more often than you answer them in time. The ratings may be generous.",
        "ui-reports",
    ),
];
