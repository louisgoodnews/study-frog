//! Part 3 of the `ui-settings` entries of the key registry (EPIC-087). Generated from `locales/en`.

use crate::registry::{KeyEntry, entry};

/// Slice 3 of `ui-settings` registry entries.
pub(super) const ENTRIES: &[KeyEntry] = &[
    entry(
        "ui-settings-home-needs-attention",
        "Needs attention",
        "ui-settings",
    ),
    entry("ui-settings-home-up-next", "Up next", "ui-settings"),
    entry(
        "ui-settings-home-nothing-due",
        "Nothing due right now",
        "ui-settings",
    ),
    entry(
        "ui-settings-home-items-ready",
        "{ $count } items ready for today",
        "ui-settings",
    ),
    entry(
        "ui-settings-home-start-today",
        "Start today's rehearsal",
        "ui-settings",
    ),
    entry(
        "ui-settings-home-start-today-hint",
        "Starts a rehearsal of what is due today.",
        "ui-settings",
    ),
    entry(
        "ui-settings-home-practice-other",
        "Practice something else",
        "ui-settings",
    ),
    entry(
        "ui-settings-home-practice-other-hint",
        "Starts a different drill.",
        "ui-settings",
    ),
    entry(
        "ui-settings-home-stat-ready",
        "items ready for today",
        "ui-settings",
    ),
    entry("ui-settings-home-streak-days", "{ $n ->", "ui-settings"),
    entry("ui-settings-home-stat-streak", "Streak", "ui-settings"),
    entry(
        "ui-settings-home-stat-vault-items",
        "Items in your vault",
        "ui-settings",
    ),
    entry(
        "ui-settings-home-reviews-today",
        "Reviews today",
        "ui-settings",
    ),
    entry("ui-settings-sched-title", "Scheduling", "ui-settings"),
    entry(
        "ui-settings-sched-toml-error",
        "studyfrog.toml is not used: { $error }",
        "ui-settings",
    ),
    entry(
        "ui-settings-sched-default-scheduler",
        "Default scheduler",
        "ui-settings",
    ),
    entry(
        "ui-settings-sched-target-retention",
        "Target retention (FSRS)",
        "ui-settings",
    ),
    entry(
        "ui-settings-sched-max-interval",
        "Maximum interval (days)",
        "ui-settings",
    ),
    entry(
        "ui-settings-sched-fam-strength",
        "Familiarity strength",
        "ui-settings",
    ),
    entry(
        "ui-settings-sched-fam-strength-val",
        "{ $value } (0 switches it off)",
        "ui-settings",
    ),
    entry("ui-settings-sched-off", "off", "ui-settings"),
    entry(
        "ui-settings-sched-fam-threshold",
        "Familiarity threshold",
        "ui-settings",
    ),
    entry(
        "ui-settings-sched-fam-threshold-val",
        "{ $percent } % (due items above it are left out)",
        "ui-settings",
    ),
    entry(
        "ui-settings-sched-fsrs-weights",
        "FSRS weights",
        "ui-settings",
    ),
    entry("ui-settings-sched-weights-custom", "custom", "ui-settings"),
    entry(
        "ui-settings-sched-weights-default",
        "published defaults",
        "ui-settings",
    ),
    entry(
        "ui-settings-sched-calibrated-start",
        "Calibrate a new card's starting difficulty from my earlier answers",
        "ui-settings",
    ),
    entry(
        "ui-settings-sched-calibrated-start-hint",
        "On: the first rating of a new card starts from your own answer times, once you have timed answers. Off: the scheduler's standard starting difficulty.",
        "ui-settings",
    ),
    entry(
        "ui-settings-sched-toml-note",
        "Edit studyfrog.toml in the vault folder, and _stack.toml next to a stack, to change these (familiarity_strength, familiarity_threshold, and familiarity = false to switch it off for one stack).",
        "ui-settings",
    ),
];
