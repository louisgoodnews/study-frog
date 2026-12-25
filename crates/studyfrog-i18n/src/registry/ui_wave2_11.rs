//! Wave 2 key registry entries, part 11: diary scales (performance, success).

use super::KeyEntry;
use crate::registry::entry;

/// Wave 2 registry entries, part 11.
pub const ENTRIES: &[KeyEntry] = &[
    entry("diary-scale-performance-name", "Performance", "ui-diary"),
    entry(
        "diary-scale-performance-question",
        "How well did you perform overall during this session?",
        "ui-diary",
    ),
    entry("diary-scale-performance-level-1-label", "Poor", "ui-diary"),
    entry(
        "diary-scale-performance-level-1-desc",
        "Struggled significantly; remembered very little and made frequent errors.",
        "ui-diary",
    ),
    entry(
        "diary-scale-performance-level-2-label",
        "Below average",
        "ui-diary",
    ),
    entry(
        "diary-scale-performance-level-2-desc",
        "Below expectations; hesitant recall with notable gaps.",
        "ui-diary",
    ),
    entry(
        "diary-scale-performance-level-3-label",
        "Average",
        "ui-diary",
    ),
    entry(
        "diary-scale-performance-level-3-desc",
        "Acceptable performance; remembered core material with expected slip-ups.",
        "ui-diary",
    ),
    entry("diary-scale-performance-level-4-label", "Good", "ui-diary"),
    entry(
        "diary-scale-performance-level-4-desc",
        "Strong performance; prompt and accurate responses across most material.",
        "ui-diary",
    ),
    entry(
        "diary-scale-performance-level-5-label",
        "Outstanding",
        "ui-diary",
    ),
    entry(
        "diary-scale-performance-level-5-desc",
        "Flawless recall; effortless mastery and immediate recall throughout.",
        "ui-diary",
    ),
    entry("diary-scale-success-name", "Goal success", "ui-diary"),
    entry(
        "diary-scale-success-question",
        "Did you achieve your intended study goal for this session?",
        "ui-diary",
    ),
    entry(
        "diary-scale-success-level-1-label",
        "Not achieved",
        "ui-diary",
    ),
    entry(
        "diary-scale-success-level-1-desc",
        "Abandoned early or failed to complete intended targets.",
        "ui-diary",
    ),
    entry(
        "diary-scale-success-level-2-label",
        "Partially achieved",
        "ui-diary",
    ),
    entry(
        "diary-scale-success-level-2-desc",
        "Completed less than half of what was planned.",
        "ui-diary",
    ),
    entry(
        "diary-scale-success-level-3-label",
        "Mostly achieved",
        "ui-diary",
    ),
    entry(
        "diary-scale-success-level-3-desc",
        "Finished the core task, leaving minor items unfinished.",
        "ui-diary",
    ),
    entry(
        "diary-scale-success-level-4-label",
        "Fully achieved",
        "ui-diary",
    ),
    entry(
        "diary-scale-success-level-4-desc",
        "Completed all planned items and reviews as intended.",
        "ui-diary",
    ),
    entry("diary-scale-success-level-5-label", "Exceeded", "ui-diary"),
    entry(
        "diary-scale-success-level-5-desc",
        "Surpassed the study goal, completing extra material or deep reviews.",
        "ui-diary",
    ),
];
