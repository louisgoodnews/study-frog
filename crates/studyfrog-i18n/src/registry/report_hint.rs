//! The hint section of the memory reports (STORY-0326): the summary, recall with and without a hint, the weekly use,
//! the most hinted items and the timing. Their English text is in the `common` file of the English catalogue.

use super::{KeyEntry, entry};

/// Registry entries of the hint section of the reports.
pub const REPORT_HINT: &[KeyEntry] = &[
    entry("reports-hints-title", "Hints", "reports"),
    entry(
        "reports-hints-none",
        "No hint has been opened in a review yet.",
        "reports",
    ),
    entry(
        "reports-hints-summary",
        "{ $hinted } of { $reviews } reviews had their hint opened.",
        "reports",
    ),
    entry(
        "reports-hints-retention",
        "Recall by interval, without a hint and with one",
        "reports",
    ),
    entry(
        "reports-hints-plain",
        "no hint: { $rate } of { $n }",
        "reports",
    ),
    entry(
        "reports-hints-hinted",
        "hint opened: { $rate } of { $n }",
        "reports",
    ),
    entry(
        "reports-hints-weekly",
        "Hint use by stack, in recent weeks",
        "reports",
    ),
    entry(
        "reports-hints-week",
        "{ $stack }, { $weeks } weeks ago: { $hinted } of { $reviews } hinted",
        "reports",
    ),
    entry(
        "reports-hints-most",
        "Items that most often needed a hint",
        "reports",
    ),
    entry(
        "reports-hints-item",
        "{ $title }: hinted { $hinted } of { $reviews }, familiarity { $percent }",
        "reports",
    ),
    entry(
        "reports-hints-item-new",
        "{ $title }: hinted { $hinted } of { $reviews }, no familiarity yet",
        "reports",
    ),
    entry(
        "reports-hints-opened",
        "Median answer { $answer }; the hint was opened after a median of { $hint } ({ $n } openings)",
        "reports",
    ),
    entry(
        "reports-hints-opened-none",
        "No hint has been opened in a run yet.",
        "reports",
    ),
];
