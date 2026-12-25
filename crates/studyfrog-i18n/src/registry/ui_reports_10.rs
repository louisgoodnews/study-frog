//! Part 10 of the `ui-reports` entries of the key registry (EPIC-087).

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-reports` area (part 10).
pub const ENTRIES: &[KeyEntry] = &[
    entry(
        "reports-survival-kpi",
        "{ $name }: { $rate } % of { $reviews } (FSRS expected { $predicted } %)",
        "ui-reports",
    ),
    entry(
        "reports-survival-kpi-empty",
        "{ $name }: no reviews yet",
        "ui-reports",
    ),
    entry(
        "reports-survival-ratio-plus",
        "t/S { $from }+",
        "ui-reports",
    ),
    entry(
        "reports-survival-ratio-range",
        "t/S { $from }-{ $to }",
        "ui-reports",
    ),
    entry(
        "reports-survival-tier-plus",
        "Stability { $from }+ days",
        "ui-reports",
    ),
    entry(
        "reports-survival-tier-range",
        "Stability { $from }-{ $to } days",
        "ui-reports",
    ),
    entry(
        "reports-survival-tier-header",
        "{ $tier } ({ $reviews } reviews)",
        "ui-reports",
    ),
    entry(
        "reports-survival-tier-header-rmse",
        "{ $tier } ({ $reviews } reviews, off by { $rmse } points (RMSE))",
        "ui-reports",
    ),
    entry(
        "reports-survival-bar",
        "{ $measured } measured, { $predicted } predicted ({ $reviews })",
        "ui-reports",
    ),
    entry("reports-survival-heading", "True retention", "ui-reports"),
    entry(
        "reports-survival-desc",
        "Recall of mature items (stability of 21 days or more) reviewed within 20 % of their interval.",
        "ui-reports",
    ),
    entry(
        "reports-survival-kpi-young",
        "Young items (stability under 21 days)",
        "ui-reports",
    ),
    entry("reports-survival-kpi-mature", "Mature items", "ui-reports"),
    entry("reports-survival-kpi-early", "Reviewed early", "ui-reports"),
    entry(
        "reports-survival-kpi-on-time",
        "Reviewed on time",
        "ui-reports",
    ),
    entry(
        "reports-survival-kpi-overdue",
        "Overdue (resilience)",
        "ui-reports",
    ),
    entry(
        "reports-survival-halflife",
        "Your memory half-life for a typical item: about { $half } days (FSRS predicts { $model }; your memory lasts { $scale } times as long).",
        "ui-reports",
    ),
    entry(
        "reports-survival-halflife-fsrs",
        "Memory half-life of a typical item, by FSRS: about { $model } days (too few reviews to measure your own).",
        "ui-reports",
    ),
    entry(
        "reports-survival-halflife-none",
        "No half-life yet.",
        "ui-reports",
    ),
    entry(
        "reports-survival-curves-heading",
        "Forgetting curves by stability",
        "ui-reports",
    ),
    entry(
        "reports-survival-curves-desc",
        "Recall by the time since the previous review relative to the stability (t/S), measured and predicted.",
        "ui-reports",
    ),
    entry(
        "reports-survival-curves-empty",
        "No spaced reviews yet.",
        "ui-reports",
    ),
    entry("reports-workload-show", "Show:", "ui-reports"),
    entry("reports-workload-days", "{ $days } days", "ui-reports"),
    entry("reports-workload-reviews", "Reviews", "ui-reports"),
];
