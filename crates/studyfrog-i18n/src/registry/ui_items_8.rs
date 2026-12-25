//! The `ui-items` entries of the key registry, part 8 (EPIC-087).

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-items` area, part 8.
pub const PART_8: &[KeyEntry] = &[
    entry("ui-items-mark-word-easy", "easy", "ui-items"),
    entry("ui-items-mark-word-medium", "medium", "ui-items"),
    entry("ui-items-mark-word-difficult", "difficult", "ui-items"),
    entry("ui-items-status-new", "Not studied yet", "ui-items"),
    entry("ui-items-status-learning", "Learning", "ui-items"),
    entry("ui-items-status-reviewing", "In review", "ui-items"),
    entry("ui-items-status-done", "Complete", "ui-items"),
    entry("ui-items-status-paused", "On hold", "ui-items"),
    entry("ui-items-status-automatic", "Automatic", "ui-items"),
    entry(
        "ui-items-status-automatic-derived",
        "Automatic ({ $status })",
        "ui-items",
    ),
    entry("ui-items-status-menu-a11y", "Item status", "ui-items"),
    entry(
        "ui-items-status-count-part",
        "{ $count } { $status }",
        "ui-items",
    ),
    entry(
        "ui-items-status-summary",
        "Status of its items: { $items }",
        "ui-items",
    ),
    entry(
        "ui-items-summary-completed",
        "completed in the last { $days } days",
        "ui-items",
    ),
    entry(
        "ui-items-summary-updated",
        "updated in the last { $days } days",
        "ui-items",
    ),
    entry(
        "ui-items-summary-created",
        "created in the last { $days } days",
        "ui-items",
    ),
    entry(
        "ui-items-summary-due-soon",
        "due in the next { $days } days",
        "ui-items",
    ),
    entry("ui-items-summary-notes", "Notes", "ui-items"),
    entry("ui-items-summary-cards", "Cards", "ui-items"),
    entry("ui-items-summary-questions", "Questions", "ui-items"),
    entry("ui-items-priority-lowest", "lowest", "ui-items"),
    entry("ui-items-priority-low", "low", "ui-items"),
    entry("ui-items-priority-medium", "medium", "ui-items"),
    entry("ui-items-priority-high", "high", "ui-items"),
    entry("ui-items-priority-highest", "highest", "ui-items"),
];
