//! Part 11 of the `ui-reports` entries of the key registry (EPIC-087).

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-reports` area (part 11).
pub const ENTRIES: &[KeyEntry] = &[
    entry("reports-workload-minutes", "Study minutes", "ui-reports"),
    entry("reports-workload-heading", "Workload ahead", "ui-reports"),
    entry(
        "reports-workload-desc",
        "Each card's FSRS or SM-2 state carried forward in 16 simulated futures, with your ratings, { $miss } % of days missed and { $new } new card(s) a day.",
        "ui-reports",
    ),
    entry(
        "reports-workload-summary",
        "About { $reviews } reviews and { $minutes } minutes of study in the next { $days } days.",
        "ui-reports",
    ),
    entry("reports-workload-pacer-heading", "Exam pacer", "ui-reports"),
    entry(
        "reports-workload-pacer-empty",
        "No stack has an exam or due date ahead. Set one on the stack page or in the calendar.",
        "ui-reports",
    ),
    entry(
        "reports-workload-cmrr-heading",
        "Workload against desired retention",
        "ui-reports",
    ),
    entry("summary-run-stopped", "Run stopped", "ui-reports"),
    entry("summary-run-finished", "Run finished", "ui-reports"),
    entry("summary-back-to-setup", "Back to setup", "ui-reports"),
    entry(
        "summary-back-to-setup-hint",
        "Goes back to the setup of the run.",
        "ui-reports",
    ),
    entry(
        "summary-practice-only",
        "Practice only: your schedule was not changed.",
        "ui-reports",
    ),
    entry("summary-review-heading", "Review", "ui-reports"),
    entry(
        "summary-empty",
        "There was nothing to rehearse.",
        "ui-reports",
    ),
    entry("summary-stat-rated", "rated", "ui-reports"),
    entry("summary-stat-skipped", "skipped", "ui-reports"),
    entry("summary-stat-total", "in total", "ui-reports"),
    entry("summary-stat-median", "median time to answer", "ui-reports"),
    entry(
        "summary-item-prev-rating",
        "Previous rating: { $rating }",
        "ui-reports",
    ),
    entry(
        "summary-item-your-mark",
        "Your mark: { $mark }",
        "ui-reports",
    ),
    entry(
        "summary-item-your-rating",
        "Your rating: { $rating }",
        "ui-reports",
    ),
    entry(
        "summary-item-suggested-rating",
        "Suggested rating: { $rating }",
        "ui-reports",
    ),
    entry(
        "summary-item-reading",
        "{ $words } words in { $seconds } s",
        "ui-reports",
    ),
    entry(
        "summary-reason-known-fast",
        "This item was rather easy for you.",
        "ui-reports",
    ),
    entry(
        "summary-reason-new-fast",
        "This new item went by very fast: it may be harder than it looked.",
        "ui-reports",
    ),
];
