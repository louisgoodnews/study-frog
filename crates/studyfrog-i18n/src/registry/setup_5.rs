//! The `setup` entries of the key registry, part 5 (TASK-0373). Generated from `locales/en`.

use super::{KeyEntry, entry};

/// Registry entries of the `setup` area, part 5.
pub const SETUP_5: &[KeyEntry] = &[
    entry("setup-sampling-label", "Typed sampling:", "setup"),
    entry("setup-sampling-all", "All items (100%)", "setup"),
    entry("setup-sampling-random-75", "Random 75%", "setup"),
    entry("setup-sampling-random-50", "Random 50%", "setup"),
    entry("setup-sampling-random-25", "Random 25%", "setup"),
    entry(
        "setup-sampling-note",
        "Cards and questions are randomly sampled for typing; remaining items flip and notes are readable references.",
        "setup",
    ),
    entry("setup-order-label", "Order", "setup"),
    entry(
        "setup-shuffle-checkbox",
        "Shuffle the order of the chosen items",
        "setup",
    ),
    entry("setup-more-options", "More options", "setup"),
    entry("setup-limit-label", "Run item limit", "setup"),
    entry("setup-limit-none", "No limit", "setup"),
    entry(
        "setup-limit-hint",
        "Caps how many items are included in this run.",
        "setup",
    ),
    entry("setup-limit-field", "Maximum number of items", "setup"),
    entry("setup-limit-placeholder", "no limit", "setup"),
    entry(
        "setup-limit-invalid",
        "Enter a whole number greater than 0, or leave empty for no limit.",
        "setup",
    ),
    entry(
        "setup-exam-schedule",
        "An exam never changes your review schedule.",
        "setup",
    ),
    entry(
        "setup-match-schedule",
        "A match round never changes your review schedule; it is saved in your history.",
        "setup",
    ),
    entry(
        "setup-schedule-update-checkbox",
        "Update my review schedule with these ratings",
        "setup",
    ),
    entry(
        "setup-schedule-practice-note",
        "Practice only: your ratings and timings are recorded, but the schedule does not change.",
        "setup",
    ),
    entry(
        "setup-requeue-checkbox",
        "Show items I rate Again once more in this run",
        "setup",
    ),
    entry(
        "setup-difficulty-checkbox",
        "Only items within a difficulty range",
        "setup",
    ),
    entry(
        "setup-difficulty-min-field",
        "Lowest difficulty (1-10)",
        "setup",
    ),
    entry(
        "setup-difficulty-max-field",
        "Highest difficulty (1-10)",
        "setup",
    ),
    entry(
        "setup-fam-checkbox",
        "Only items I am less familiar with than a level",
        "setup",
    ),
    entry("setup-fam-field", "Less familiar than (percent)", "setup"),
    entry(
        "setup-match-rules",
        "Match: the pairs of your items, shown as tiles to join in pairs. Each pair counts as a rating in your history; it does not change your review schedule.",
        "setup",
    ),
];
