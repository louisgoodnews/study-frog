//! The `setup` entries of the key registry, part 6 (TASK-0373). Generated from `locales/en`.

use super::{KeyEntry, entry};

/// Registry entries of the `setup` area, part 6.
pub const SETUP_6: &[KeyEntry] = &[
    entry("setup-format-label", "How", "setup"),
    entry("setup-mode-flip", "Flip cards", "setup"),
    entry("setup-mode-answer", "Type answers", "setup"),
    entry("setup-mode-exam", "Exam", "setup"),
    entry("setup-mode-match", "Match", "setup"),
    entry("setup-match-drill-button", "Match Mode Drill", "setup"),
    entry("setup-match-drill-hint", "Starts a match drill.", "setup"),
    entry(
        "setup-cloze-checkbox",
        "Cloze cards only (items with gaps)",
        "setup",
    ),
    entry(
        "setup-cloze-hint",
        "Runs only the items whose text has {\"{\"}{\"{\"}c1::gaps{\"}\"}{\"}\"}.",
        "setup",
    ),
    entry("setup-time-label", "Time", "setup"),
    entry("setup-pacing-free", "No clock", "setup"),
    entry("setup-pacing-countdown", "Countdown", "setup"),
    entry("setup-pacing-count-up", "Count up", "setup"),
    entry(
        "setup-pacing-count-up-note",
        "The time used is shown. The run goes on until the last item or until you stop it.",
        "setup",
    ),
    entry(
        "setup-pacing-countdown-note",
        "The run ends by itself when the time is up; the item on screen then counts as not answered.",
        "setup",
    ),
    entry("setup-pacing-minutes", "{ $minutes } minutes", "setup"),
    entry(
        "setup-pacing-minutes-field",
        "Countdown minutes (1-180)",
        "setup",
    ),
];
