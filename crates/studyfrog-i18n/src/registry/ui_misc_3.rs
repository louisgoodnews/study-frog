//! The `ui-misc` entries of the key registry, part 3 (EPIC-087).

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-misc` area (part 3).
pub const ENTRIES: &[KeyEntry] = &[
    entry("ui-misc-console-filter-all", "All", "ui-misc"),
    entry("ui-misc-console-filter-stdout", "Stdout", "ui-misc"),
    entry(
        "ui-misc-console-filter-stderr",
        "Stderr / Errors",
        "ui-misc",
    ),
    entry("ui-misc-console-filter-events", "Events", "ui-misc"),
    entry("ui-misc-console-search-hint", "Search output", "ui-misc"),
    entry("ui-misc-console-export", "Export log", "ui-misc"),
    entry(
        "ui-misc-console-export-hint",
        "Writes the whole transcript, with the time of each line, to logs/script_runs.log in the vault.",
        "ui-misc",
    ),
    entry("ui-misc-console-jobs", "Jobs", "ui-misc"),
    entry(
        "ui-misc-console-jobs-hint",
        "The scheduled and event-bound jobs: their next runs, switching them on or off, and running one now.",
        "ui-misc",
    ),
    entry("ui-misc-console-clear", "Clear Output", "ui-misc"),
    entry(
        "ui-misc-console-clear-hint",
        "Clears the output of the script.",
        "ui-misc",
    ),
    entry(
        "ui-misc-console-empty",
        "No entries for selected filter. Type a command or run FrogScript above.",
        "ui-misc",
    ),
    entry("ui-misc-focus-word", "Focus", "ui-misc"),
    entry("ui-misc-focus-paused", "Paused", "ui-misc"),
    entry("ui-misc-focus-break", "Break", "ui-misc"),
    entry("ui-misc-focus-clock", "{ $label } { $clock }", "ui-misc"),
    entry(
        "ui-misc-focus-tip-stack",
        "Focus timer · { $stack }",
        "ui-misc",
    ),
    entry("ui-misc-focus-tip", "Focus timer", "ui-misc"),
    entry("ui-misc-focus-pause", "Pause the timer", "ui-misc"),
    entry("ui-misc-focus-start", "Start focusing", "ui-misc"),
    entry("ui-misc-focus-resume", "Resume the timer", "ui-misc"),
    entry(
        "ui-misc-focus-go-hint",
        "Starts or resumes the focus timer.",
        "ui-misc",
    ),
    entry("ui-misc-focus-skip-break", "Skip the break", "ui-misc"),
    entry(
        "ui-misc-focus-skip-break-hint",
        "Skips the break and goes on with the run.",
        "ui-misc",
    ),
    entry("ui-misc-focus-reset", "Reset the timer", "ui-misc"),
    entry(
        "ui-misc-focus-reset-hint",
        "Sets the timer back to zero.",
        "ui-misc",
    ),
    entry("ui-misc-focus-custom-work", "Custom: work", "ui-misc"),
    entry("ui-misc-focus-min", "min", "ui-misc"),
    entry("ui-misc-focus-custom-break", "break", "ui-misc"),
    entry("ui-misc-focus-no-stack", "No stack", "ui-misc"),
    entry("ui-misc-focus-stack", "Stack", "ui-misc"),
    entry("ui-misc-focus-menu-title", "Work and breaks", "ui-misc"),
    entry(
        "ui-misc-focus-blocks",
        "{ $blocks } work block(s) done. A long break follows every { $every }th.",
        "ui-misc",
    ),
    entry(
        "ui-misc-focus-done-title",
        "Focus session complete ({ $minutes } min)",
        "ui-misc",
    ),
    entry(
        "ui-misc-focus-start-break",
        "Start break ({ $minutes } min)",
        "ui-misc",
    ),
    entry(
        "ui-misc-focus-start-break-hint",
        "Starts the break.",
        "ui-misc",
    ),
];
