//! Part 07 of the `ui-modals` entries of the key registry (EPIC-087).

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-modals` area (part 07).
pub(super) const ENTRIES: &[KeyEntry] = &[
    entry("ui-modals-mock-exact", "Exact counts", "ui-modals"),
    entry(
        "ui-modals-mock-exact-a11y",
        "Mix by exact counts",
        "ui-modals",
    ),
    entry(
        "ui-modals-mock-exact-hint",
        "Set the exact number of questions for each enabled format.",
        "ui-modals",
    ),
    entry("ui-modals-mock-inc-sym", "+", "ui-modals"),
    entry(
        "ui-modals-mock-inc-total-a11y",
        "Increase total questions",
        "ui-modals",
    ),
    entry(
        "ui-modals-mock-inc-total-hint",
        "Increase total questions by 1.",
        "ui-modals",
    ),
    entry(
        "ui-modals-mock-inc-val-a11y",
        "Increase { $format }",
        "ui-modals",
    ),
    entry(
        "ui-modals-mock-inc-val-hint",
        "Increase { $format } value.",
        "ui-modals",
    ),
    entry(
        "ui-modals-mock-include-a11y",
        "Include { $format }",
        "ui-modals",
    ),
    entry("ui-modals-mock-mix-by", "Mix by:", "ui-modals"),
    entry("ui-modals-mock-proportions", "Proportions", "ui-modals"),
    entry(
        "ui-modals-mock-proportions-a11y",
        "Mix by proportions",
        "ui-modals",
    ),
    entry(
        "ui-modals-mock-proportions-hint",
        "Set relative weights and let StudyFrog scale them to the total question count.",
        "ui-modals",
    ),
    entry("ui-modals-mock-q-pill", "{ $count } q", "ui-modals"),
    entry("ui-modals-mock-reset", "Reset defaults", "ui-modals"),
    entry(
        "ui-modals-mock-reset-hint",
        "Restore the default mix across all six item formats.",
        "ui-modals",
    ),
    entry(
        "ui-modals-mock-summary",
        "Summary: { $parts } · { $total } questions",
        "ui-modals",
    ),
    entry(
        "ui-modals-mock-summary-part",
        "{ $format } ({ $count })",
        "ui-modals",
    ),
    entry("ui-modals-mock-title", "Configure mock exam", "ui-modals"),
    entry("ui-modals-mock-total-a11y", "Total questions", "ui-modals"),
    entry(
        "ui-modals-mock-total-exact",
        "Total: { $total } questions",
        "ui-modals",
    ),
    entry(
        "ui-modals-mock-total-label",
        "Total questions:",
        "ui-modals",
    ),
    entry(
        "ui-modals-mock-total-range-hint",
        "Total questions across all selected formats (1 to 50).",
        "ui-modals",
    ),
    entry("ui-modals-mock-unit-count", "count", "ui-modals"),
    entry("ui-modals-mock-unit-weight", "weight", "ui-modals"),
    entry(
        "ui-modals-mock-val-a11y",
        "{ $format } { $unit }",
        "ui-modals",
    ),
    entry(
        "ui-modals-mock-val-hint",
        "{ $format } { $unit }.",
        "ui-modals",
    ),
    entry("ui-modals-no", "no", "ui-modals"),
    entry(
        "ui-modals-notify-action-a11y",
        "{ $action }: { $text }",
        "ui-modals",
    ),
    entry(
        "ui-modals-notify-action-hint",
        "Acts on this notification.",
        "ui-modals",
    ),
];
