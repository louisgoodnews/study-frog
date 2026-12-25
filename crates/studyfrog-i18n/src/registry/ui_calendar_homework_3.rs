//! Part 3 of the `ui-calendar` homework and repeat entries of the key registry (EPIC-087).

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-calendar` area (repeat and homework labels).
pub const ENTRIES: &[KeyEntry] = &[
    entry("calendar-repeat-never", "Does not repeat", "ui-calendar"),
    entry("calendar-repeat-daily", "Daily", "ui-calendar"),
    entry("calendar-repeat-weekly", "Weekly", "ui-calendar"),
    entry("calendar-repeat-monthly", "Monthly", "ui-calendar"),
    entry(
        "calendar-repeat-every",
        "Repeat every (interval)",
        "ui-calendar",
    ),
    entry("calendar-repeat-ends-forever", "Never ends", "ui-calendar"),
    entry("calendar-repeat-ends-on", "Ends on a date", "ui-calendar"),
    entry(
        "calendar-repeat-ends-after",
        "Ends after a count",
        "ui-calendar",
    ),
    entry(
        "calendar-repeat-ends-value",
        "End date or count",
        "ui-calendar",
    ),
    entry(
        "calendar-homework-priority-label-low",
        "Low priority",
        "ui-calendar",
    ),
    entry(
        "calendar-homework-priority-label-medium",
        "Medium priority",
        "ui-calendar",
    ),
    entry(
        "calendar-homework-priority-label-high",
        "High priority",
        "ui-calendar",
    ),
    entry(
        "calendar-homework-estimate-min",
        "{ $min } min",
        "ui-calendar",
    ),
    entry(
        "calendar-homework-estimate-h",
        "{ $hours } h",
        "ui-calendar",
    ),
    entry(
        "calendar-homework-estimate-h-min",
        "{ $hours } h { $min } min",
        "ui-calendar",
    ),
    entry("calendar-homework-advance-start", "Start", "ui-calendar"),
    entry(
        "calendar-homework-advance-complete",
        "Complete",
        "ui-calendar",
    ),
    entry("calendar-homework-advance-reopen", "Reopen", "ui-calendar"),
];
