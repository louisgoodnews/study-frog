//! Part 08 of the `ui-reports` entries of the key registry (EPIC-087).

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-reports` area (part 08).
pub const ENTRIES: &[KeyEntry] = &[
    entry(
        "reports-habits-trough",
        "It is lowest { $window }.",
        "ui-reports",
    ),
    entry(
        "reports-habits-no-trough",
        "No other two hours in a row have enough reviews to name a low point.",
        "ui-reports",
    ),
    entry(
        "reports-habits-not-enough",
        "Not enough reviews yet: two hours in a row need { $min } reviews each before one is recommended.",
        "ui-reports",
    ),
    entry("reports-habits-by-weekday", "By weekday", "ui-reports"),
    entry(
        "reports-habits-weekday-summary",
        "Best on { $best }, weakest on { $worst }.",
        "ui-reports",
    ),
    entry(
        "reports-habits-pace-detail",
        "of { $reviews }, { $median }",
        "ui-reports",
    ),
    entry(
        "reports-habits-fatigue-heading",
        "Within a run",
        "ui-reports",
    ),
    entry(
        "reports-habits-fatigue-desc",
        "Recall and time to reveal by how long the run had been going (pauses left out) and by the item's place in it.",
        "ui-reports",
    ),
    entry(
        "reports-habits-inflection",
        "Your accuracy holds for about { $minutes } minutes; after that the median time to answer rises { $rise } % and recall drops { $drop } points. Runs of about { $minutes } minutes suit you.",
        "ui-reports",
    ),
    entry(
        "reports-habits-inflection-items",
        "Your accuracy holds for about { $minutes } minutes (about { $items } items); after that the median time to answer rises { $rise } % and recall drops { $drop } points. Runs of about { $minutes } minutes suit you.",
        "ui-reports",
    ),
    entry(
        "reports-habits-steady",
        "No point of fatigue found in { $sessions } run(s): recall and pace hold steady.",
        "ui-reports",
    ),
    entry(
        "reports-habits-no-runs",
        "No runs recorded yet.",
        "ui-reports",
    ),
    entry(
        "reports-habits-first-ten",
        "First ten minutes: { $pace }",
        "ui-reports",
    ),
    entry("reports-leeches-heading", "Leeches", "ui-reports"),
    entry(
        "reports-leeches-desc",
        "Items that keep failing or eat time: at least 4 lapses, 3 hard or forgotten in a row, 3 times the stack's usual time, or 6 reviews and still under 7 days of stability.",
        "ui-reports",
    ),
    entry("reports-leeches-none", "No leeches.", "ui-reports"),
    entry(
        "reports-pairs-heading",
        "Items that get confused",
        "ui-reports",
    ),
    entry(
        "reports-pairs-desc",
        "Pairs forgotten close together that look alike, share a tag or link to each other. Drill them side by side to tell them apart.",
        "ui-reports",
    ),
    entry(
        "reports-pairs-none",
        "No pairs that get confused.",
        "ui-reports",
    ),
    entry(
        "reports-leech-edit",
        "Edit or split { $title }",
        "ui-reports",
    ),
    entry(
        "reports-leech-edit-hint",
        "Opens this for editing, or splits it.",
        "ui-reports",
    ),
    entry("reports-leech-pause", "Pause { $title }", "ui-reports"),
    entry("reports-leech-pause-hint", "Pauses this.", "ui-reports"),
    entry("reports-leech-drill", "Drill { $title }", "ui-reports"),
    entry(
        "reports-leech-drill-hint",
        "Starts a drill on this item.",
        "ui-reports",
    ),
];
