//! Part 07 of the `ui-games` entries of the key registry (EPIC-087).

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-games` area (part 07).
pub const ENTRIES: &[KeyEntry] = &[
    entry("games-sequence-title", "Sequence Order", "games"),
    entry(
        "games-setup-sequence-hint",
        "Reorder shuffled due items into their canonical progression and drill any misses.",
        "games",
    ),
    entry("games-quiz-title", "Quiz Grid", "games"),
    entry(
        "games-setup-quiz-hint",
        "Pick stack categories across 100-300 point tiers prioritized by due status.",
        "games",
    ),
    entry("games-setup-blitz", "Check Blitz readiness", "games"),
    entry(
        "games-setup-blitz-hint",
        "Checks whether enough learned items exist for timed Blitz (Guardrail G2 excludes unseen items).",
        "games",
    ),
    entry("games-sequence-moves", "Moves: { $moves }", "games"),
    entry("games-sequence-up", "Up", "games"),
    entry(
        "games-sequence-up-hint",
        "Moves this step one slot earlier.",
        "games",
    ),
    entry("games-sequence-down", "Down", "games"),
    entry(
        "games-sequence-down-hint",
        "Moves this step one slot later.",
        "games",
    ),
    entry("games-sequence-out-of-order", "Out of order", "games"),
    entry("games-sequence-check", "Check order", "games"),
    entry(
        "games-sequence-check-hint",
        "Grades your sequence arrangement.",
        "games",
    ),
    entry(
        "games-sequence-result",
        "Exact positions: { $exact }/{ $total } ({ $pct }%)",
        "games",
    ),
    entry("games-close", "Close", "games"),
    entry(
        "games-drill-missed-flip-hint",
        "Starts a targeted PracticeOnly Flip drill for missed items.",
        "games",
    ),
    entry(
        "games-survival-hud",
        "Hearts: { $hearts }  -  Streak: { $streak }  -  Best: { $best }",
        "games",
    ),
    entry("games-survival-cleared", "Survival cleared", "games"),
    entry("games-survival-out", "Out of hearts", "games"),
    entry(
        "games-survival-debrief",
        "Accuracy: { $pct }% ({ $answered } answered)  -  Best streak: { $best }  -  Due/weak items: { $due }",
        "games",
    ),
    entry("games-correct", "Correct", "games"),
    entry(
        "games-survival-correct-hint",
        "Keeps your streak alive.",
        "games",
    ),
    entry("games-survival-missed", "Missed (-1 heart)", "games"),
    entry(
        "games-survival-missed-hint",
        "Costs 1 heart and marks item for post-run drill.",
        "games",
    ),
    entry("games-show-answer", "Show answer", "games"),
    entry(
        "games-survival-reveal-hint",
        "Reveals the answer to check your recall.",
        "games",
    ),
    entry("games-quiz-points", "Points: { $points }", "games"),
];
