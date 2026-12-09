//! The `setup` entries of the key registry, part 4 (TASK-0373). Generated from `locales/en`.

use super::{KeyEntry, entry};

/// Registry entries of the `setup` area, part 4.
pub const SETUP_4: &[KeyEntry] = &[
    entry("setup-next-review-button", "Next: review", "setup"),
    entry(
        "setup-next-review-hint",
        "Goes on to the review step.",
        "setup",
    ),
    entry("setup-start-button", "Start rehearsal", "setup"),
    entry(
        "setup-start-hint",
        "Starts the run with these settings.",
        "setup",
    ),
    entry("setup-count-counting", "Counting matching items…", "setup"),
    entry("setup-count-matches", "{ $count } items match", "setup"),
    entry(
        "setup-count-failed",
        "Could not count: { $reason }",
        "setup",
    ),
    entry("setup-preset-spaced", "Spaced repetition", "setup"),
    entry("setup-preset-in-order", "Everything, in order", "setup"),
    entry("setup-preset-shuffled", "Everything, shuffled", "setup"),
    entry("setup-preset-hardest", "Hardest first", "setup"),
    entry("setup-preset-stalest", "Not seen for longest", "setup"),
    entry(
        "setup-preset-hint",
        "Uses this preset for the run.",
        "setup",
    ),
    entry("setup-order-due", "Due first", "setup"),
    entry("setup-order-sequential", "In order", "setup"),
    entry("setup-order-hardest", "Hardest first", "setup"),
    entry("setup-order-easiest", "Easiest first", "setup"),
    entry("setup-order-stalest", "Not seen for longest", "setup"),
    entry(
        "setup-order-lowest-retrievability",
        "Most likely forgotten",
        "setup",
    ),
    entry(
        "setup-order-least-familiar",
        "Least familiar first",
        "setup",
    ),
    entry("setup-state-any", "Any", "setup"),
    entry("setup-state-new", "New only", "setup"),
    entry("setup-state-learned", "Already learned", "setup"),
    entry("setup-state-due", "Due now", "setup"),
    entry("setup-state-not-due", "Not due yet", "setup"),
    entry(
        "setup-exam-rules",
        "Exam: every card and question once, answered in writing. You cannot skip, go back or see an answer; a submitted answer is locked. Your answers are compared with the references and graded at the end (60 % to pass, A+ / 1+ from 95 %). Notes are left out.",
        "setup",
    ),
];
