//! Part 09 of the `ui-games` entries of the key registry (EPIC-087).

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-games` area (part 09).
pub const ENTRIES: &[KeyEntry] = &[
    entry("games-new-round", "New round", "games"),
    entry(
        "games-new-round-hint",
        "Deals a fresh set of pairs from the selected scope.",
        "games",
    ),
    entry("games-match-restart", "Restart", "games"),
    entry(
        "games-match-restart-hint",
        "Reshuffles the current round.",
        "games",
    ),
    entry("games-match-streak", "Streak: { $streak }x", "games"),
    entry("games-match-badge-prompt", "Prompt", "games"),
    entry("games-match-badge-answer", "Answer", "games"),
    entry("games-match-complete", "Match Complete", "games"),
    entry(
        "games-match-accuracy",
        "First-try accuracy: { $pct }% ({ $clean }/{ $total } clean)",
        "games",
    ),
    entry(
        "games-match-stats",
        "Time: { $time }   |   Mismatches: { $mismatches }   |   Best Streak: { $best }x",
        "games",
    ),
    entry(
        "games-match-due-pairs",
        "Due or low-familiarity pairs: { $due }/{ $total }",
        "games",
    ),
    entry(
        "games-match-points",
        "Points: { $score } (session best: { $best })",
        "games",
    ),
    entry("games-match-switch-due", "Switch to Due first", "games"),
    entry(
        "games-match-switch-due-hint",
        "Prioritizes due and low-familiarity items in Match mode.",
        "games",
    ),
    entry("games-match-unknown-pair", "unknown pair", "games"),
    entry(
        "games-match-confused-with",
        "Confused with: { $prompt } ({ $count }x)",
        "games",
    ),
    entry("games-match-round-review", "Round review", "games"),
    entry(
        "games-match-all-clean",
        "All pairs matched on the first try.",
        "games",
    ),
    entry(
        "games-match-drill-hint",
        "Starts a practice-only active recall drill on the items missed in this round.",
        "games",
    ),
    entry("games-match-play-again", "Play Again", "games"),
    entry(
        "games-match-play-again-hint",
        "Reshuffles and replays the same round.",
        "games",
    ),
    entry("games-match-done", "Done", "games"),
    entry(
        "games-math-keypad-into",
        "Keypad types into: { $step }",
        "games",
    ),
    entry(
        "games-math-keypad-hint",
        "Types this key into the row the keypad shows.",
        "games",
    ),
    entry("games-math-verdict-ok", "Correct. Well worked.", "games"),
    entry(
        "games-math-verdict-row",
        "The final answer is within tolerance, but a working row is wrong.",
        "games",
    ),
    entry(
        "games-math-verdict-outside",
        "Not yet: the answer is outside the tolerance.",
        "games",
    ),
    entry("games-math-check-row", "Check the row { $label }.", "games"),
];
