//! Part 04 of the `ui-games` entries of the key registry (EPIC-087).

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-games` area (part 04).
pub const ENTRIES: &[KeyEntry] = &[
    entry(
        "games-sched-side-add-hint",
        "Creates an exam and schedules its items across a preparation window.",
        "games",
    ),
    entry("games-sched-pill", "exam", "games"),
    entry(
        "games-sched-side-meta",
        "Exam: { $date } · { $weeks } week(s)",
        "games",
    ),
    entry(
        "games-sched-side-today",
        "Scheduled today: { $items } item(s) ({ $new } new, { $review } review)",
        "games",
    ),
    entry(
        "games-sched-side-rehearse",
        "Rehearse { $title } items",
        "games",
    ),
    entry(
        "games-sched-side-rehearse-hint",
        "Starts a rehearsal run for today's scheduled exam items.",
        "games",
    ),
    entry("games-sched-side-edit", "Edit { $title }", "games"),
    entry(
        "games-sched-side-edit-hint",
        "Edits this exam's targets and preparation window.",
        "games",
    ),
    entry(
        "games-sched-side-rebalance",
        "Rebalance { $title }",
        "games",
    ),
    entry(
        "games-sched-side-rebalance-hint",
        "Re-balances remaining exam study blocks from today.",
        "games",
    ),
    entry("games-sched-side-delete", "Delete { $title }", "games"),
    entry(
        "games-sched-side-delete-hint",
        "Deletes this exam schedule.",
        "games",
    ),
    entry("games-bio-quick-log", "Quick log", "games"),
    entry("games-bio-ate-now", "Ate (just now)", "games"),
    entry("games-bio-drank-now", "Drank (just now)", "games"),
    entry("games-bio-slept-7h", "Slept 7h (last night)", "games"),
    entry(
        "games-bio-record-hint",
        "Records a { $kind } event.",
        "games",
    ),
    entry("games-bio-timing-label", "Check-in timing:", "games"),
    entry("games-bio-timing-off", "Off", "games"),
    entry("games-bio-timing-mid", "Mid-run", "games"),
    entry("games-bio-timing-post", "Post-run", "games"),
    entry("games-bio-timing-both", "Both", "games"),
    entry(
        "games-bio-timing-hint",
        "Chooses when rehearsal prompts for bio check-ins.",
        "games",
    ),
    entry("games-bio-loading", "Loading bio summary…", "games"),
    entry(
        "games-bio-24h-heading",
        "Last 24 hours & recall correlation",
        "games",
    ),
    entry(
        "games-bio-summary-line",
        "Meals: { $meals }   |   Drinks: { $drinks }   |   Sleep: { $sleep } min   |   Total logged: { $total }",
        "games",
    ),
    entry("games-bio-no-data", "no data", "games"),
    entry(
        "games-bio-corr-line",
        "Hydrated (<3h) recall: { $hydrated } vs. other: { $dehydrated }  |  Fed (<5h): { $fed } vs. other: { $unfed }",
        "games",
    ),
];
