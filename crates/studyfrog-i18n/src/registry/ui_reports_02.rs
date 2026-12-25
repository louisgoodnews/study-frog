//! Part 02 of the `ui-reports` entries of the key registry (EPIC-087).

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-reports` area (part 02).
pub const ENTRIES: &[KeyEntry] = &[
    entry("reports-tab-habits", "Habits", "ui-reports"),
    entry(
        "reports-tab-habits-hint",
        "Shows recall by hour, weekday and run fatigue.",
        "ui-reports",
    ),
    entry("reports-tab-leeches", "Leeches", "ui-reports"),
    entry(
        "reports-tab-leeches-hint",
        "Lists struggling items and confused pairs.",
        "ui-reports",
    ),
    entry("reports-tab-workload", "Workload", "ui-reports"),
    entry(
        "reports-tab-workload-hint",
        "Shows simulated future workload, exam pacers and CMRR.",
        "ui-reports",
    ),
    entry("reports-tab-bio", "Bio", "ui-reports"),
    entry(
        "reports-tab-bio-hint",
        "Logs and correlates hydration, meals and sleep with recall.",
        "ui-reports",
    ),
    entry("reports-exp-period-all", "All time", "ui-reports"),
    entry("reports-exp-period-30d", "Last 30 days", "ui-reports"),
    entry("reports-exp-period-7d", "Last 7 days", "ui-reports"),
    entry(
        "reports-exp-loading",
        "Looking at your history…",
        "ui-reports",
    ),
    entry(
        "reports-exp-no-reviews",
        "No reviews here yet for this period.",
        "ui-reports",
    ),
    entry(
        "reports-exp-crumb-hint",
        "Goes back to this stack or folder.",
        "ui-reports",
    ),
    entry(
        "reports-exp-period-a11y",
        "Period: { $label }",
        "ui-reports",
    ),
    entry("reports-exp-open-item", "Open the item", "ui-reports"),
    entry(
        "reports-exp-open-item-hint",
        "Opens this item in the editor.",
        "ui-reports",
    ),
    entry("reports-exp-every-review", "Every review", "ui-reports"),
    entry(
        "reports-exp-not-reviewed",
        "Not reviewed in this period.",
        "ui-reports",
    ),
    entry("reports-exp-by-subject", "By subject", "ui-reports"),
    entry(
        "reports-exp-subject-stats",
        "{ $reviews } reviews, { $percent } good or easy",
        "ui-reports",
    ),
    entry("reports-exp-stacks", "Stacks", "ui-reports"),
    entry("reports-exp-inside", "Inside", "ui-reports"),
    entry("reports-exp-kind-stack", "stack", "ui-reports"),
    entry(
        "reports-exp-open-row-hint",
        "Opens this stack or item.",
        "ui-reports",
    ),
];
