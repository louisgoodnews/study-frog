//! Part 13 of the `ui-modals` entries of the key registry (EPIC-087).

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-modals` area (part 13).
pub(super) const ENTRIES: &[KeyEntry] = &[
    entry("ui-modals-transfer-tab-source", "Source", "ui-modals"),
    entry(
        "ui-modals-transfer-tab-source-hint",
        "Pick the file or folder to import.",
        "ui-modals",
    ),
    entry(
        "ui-modals-transfer-tab-preview-hint",
        "Review the items found before importing.",
        "ui-modals",
    ),
    entry(
        "ui-modals-transfer-tab-preview-a11y",
        "Preview pane",
        "ui-modals",
    ),
    entry(
        "ui-modals-mock-breakdown-row",
        "{ $name }: { $earned } / { $possible }",
        "ui-modals",
    ),
    entry("ui-modals-mock-breakdown-pct", "{ $pct } %", "ui-modals"),
    entry(
        "ui-modals-mock-score-points",
        "{ $earned } / { $possible } points",
        "ui-modals",
    ),
    entry("ui-modals-mock-not-counted", "not counted", "ui-modals"),
    entry(
        "ui-modals-mock-question-head",
        "{ $num }. ({ $score }, { $topic }) { $prompt }",
        "ui-modals",
    ),
    entry(
        "ui-modals-mock-your-answer",
        "Your answer: { $answer }",
        "ui-modals",
    ),
    entry("ui-modals-mock-answer-none", "(none)", "ui-modals"),
    entry(
        "ui-modals-mock-expected-answer",
        "Expected answer: { $answer }",
        "ui-modals",
    ),
    entry("ui-modals-mock-point-made", "Made", "ui-modals"),
    entry("ui-modals-mock-point-missing", "Missing", "ui-modals"),
];
