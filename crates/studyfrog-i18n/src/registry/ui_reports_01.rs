//! Part 01 of the `ui-reports` entries of the key registry (EPIC-087).

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-reports` area (part 01).
pub const ENTRIES: &[KeyEntry] = &[
    entry("achievements-heading", "Achievements", "ui-reports"),
    entry(
        "achievements-unlocked-row",
        "{ $title } - unlocked { $when }",
        "ui-reports",
    ),
    entry(
        "achievements-group-caption",
        "{ $group } ({ $done } / { $total } unlocked)",
        "ui-reports",
    ),
    entry("reports-computing", "Computing the reports…", "ui-reports"),
    entry("reports-no-reviews", "No reviews yet.", "ui-reports"),
    entry("reports-open-item-hint", "Opens this item.", "ui-reports"),
    entry("reports-unit-sec", "{ $value } s", "ui-reports"),
    entry("reports-unit-min", "{ $value } min", "ui-reports"),
    entry("reports-heading", "Reports", "ui-reports"),
    entry("reports-export-csv", "Export as CSV", "ui-reports"),
    entry(
        "reports-export-csv-hint",
        "Write the reports as a CSV file into the exports folder of the vault.",
        "ui-reports",
    ),
    entry("reports-save-csv", "Save CSV to...", "ui-reports"),
    entry(
        "reports-save-csv-hint",
        "Choose a folder and write the reports there as a CSV file.",
        "ui-reports",
    ),
    entry("reports-tab-performance", "Performance", "ui-reports"),
    entry(
        "reports-tab-performance-hint",
        "Shows performance across stacks and items.",
        "ui-reports",
    ),
    entry("reports-tab-memory", "Memory and forecast", "ui-reports"),
    entry(
        "reports-tab-memory-hint",
        "Shows retention, answer times, survival curves and forecast.",
        "ui-reports",
    ),
    entry("reports-tab-familiarity", "Familiarity", "ui-reports"),
    entry(
        "reports-tab-familiarity-hint",
        "Shows familiarity distribution by stack and subject.",
        "ui-reports",
    ),
    entry("reports-tab-calibration", "Self-assessment", "ui-reports"),
    entry(
        "reports-tab-calibration-hint",
        "Compares diary self-ratings with objective accuracy.",
        "ui-reports",
    ),
    entry("reports-tab-cognitive", "Cognitive profile", "ui-reports"),
    entry(
        "reports-tab-cognitive-hint",
        "Shows learning velocity, latency, semantic trend and difficulty.",
        "ui-reports",
    ),
    entry("reports-tab-runs", "Runs", "ui-reports"),
    entry(
        "reports-tab-runs-hint",
        "Lists past rehearsal and exam runs.",
        "ui-reports",
    ),
];
