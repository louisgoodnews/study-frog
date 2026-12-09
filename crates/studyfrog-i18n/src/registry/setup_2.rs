//! The `setup` entries of the key registry, part 2 (TASK-0373). Generated from `locales/en`.

use super::{KeyEntry, entry};

/// Registry entries of the `setup` area, part 2.
pub const SETUP_2: &[KeyEntry] = &[
    entry(
        "setup-review-effect-update",
        "Your ratings update the review schedule.",
        "setup",
    ),
    entry(
        "setup-review-effect-practice",
        "Practice only: the review schedule does not change.",
        "setup",
    ),
    entry("setup-review-what-head", "What", "setup"),
    entry("setup-review-how-head", "How", "setup"),
    entry("setup-review-schedule-head", "Schedule", "setup"),
    entry("setup-review-change-button", "Change { $head }", "setup"),
    entry("setup-review-change-hint", "Changes this.", "setup"),
    entry("setup-kind-notes", "Notes", "setup"),
    entry("setup-kind-cards", "Cards", "setup"),
    entry("setup-kind-questions", "Questions", "setup"),
    entry("setup-stacks-group", "Stacks", "setup"),
    entry("setup-stacks-nested", ", { $count } inside", "setup"),
    entry("setup-stacks-items", "{ $items } items{ $inside }", "setup"),
    entry(
        "setup-stacks-empty",
        "There are no stacks yet. Use Create to make one.",
        "setup",
    ),
    entry("setup-narrow-group", "Narrow it down (optional)", "setup"),
    entry("setup-kinds-label", "Kinds of item", "setup"),
    entry(
        "setup-kinds-none-note",
        "Nothing ticked means all kinds.",
        "setup",
    ),
    entry(
        "setup-tags-field",
        "Tags (any of, comma separated)",
        "setup",
    ),
    entry("setup-tags-placeholder", "e.g. grammar, verbs", "setup"),
    entry("setup-timing-stopwatch", "Stopwatch", "setup"),
    entry("setup-timing-seconds", "{ $seconds } s", "setup"),
    entry(
        "setup-timing-stopwatch-hint",
        "Memory game without a limit: the fastest clear wins.",
        "setup",
    ),
    entry(
        "setup-timing-countdown-hint",
        "Memory game against a { $seconds }-second countdown.",
        "setup",
    ),
    entry("setup-step-what-tab", "1  What", "setup"),
    entry("setup-step-how-tab", "2  How", "setup"),
    entry("setup-step-review-tab", "3  Review", "setup"),
];
