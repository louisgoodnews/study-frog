//! Part 10 of the `ui-games` entries of the key registry (EPIC-087).

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-games` area (part 10).
pub const ENTRIES: &[KeyEntry] = &[
    entry("games-math-full-solution", "Full solution", "games"),
    entry(
        "games-math-person-score",
        "A person scores { $raw } on this test (mean { $mean }, s_x { $sx }).",
        "games",
    ),
    entry(
        "games-math-z-t-iq",
        "z = { $z }, T score = { $t }, IQ-scale score = { $iq }.",
        "games",
    ),
    entry(
        "games-math-ci-band",
        "95% confidence band for the true score: { $low } to { $high }.",
        "games",
    ),
    entry(
        "games-math-problem",
        "A test has standard deviation s_x = { $sx } and reliability r_xx = { $rxx }. Compute the standard error of measurement s_e.",
        "games",
    ),
    entry(
        "games-math-working-label",
        "Working (optional), then the answer",
        "games",
    ),
    entry("games-math-check", "Check", "games"),
    entry(
        "games-math-check-hint",
        "Checks the working rows you typed, then the answer.",
        "games",
    ),
    entry(
        "games-math-hint-hint",
        "Reveals the value of the next working row. The answer is not marked.",
        "games",
    ),
    entry("games-math-show-solution", "Show full solution", "games"),
    entry(
        "games-math-show-solution-hint",
        "Shows each step of the solution with its value.",
        "games",
    ),
    entry("games-math-new", "New problem", "games"),
    entry(
        "games-math-new-hint",
        "A new problem with other values.",
        "games",
    ),
    entry("games-math-close", "Close drill", "games"),
    entry(
        "games-math-close-hint",
        "Closes the math drill and returns to the setup.",
        "games",
    ),
    entry("games-math-working-aria", "Working { $step }", "games"),
    entry("games-math-answer-hint", "the answer", "games"),
    entry("games-math-answer-aria", "Answer s_e", "games"),
    entry("games-memory-loading", "Reading the cards…", "games"),
    entry("games-memory-close", "Close game", "games"),
    entry(
        "games-memory-close-hint",
        "Closes the memory game and returns to the setup.",
        "games",
    ),
    entry("games-memory-time", "Time { $time }", "games"),
    entry(
        "games-memory-hud-rest",
        "·  Moves { $moves }  ·  Pairs left { $left }  ·  Streak { $streak }",
        "games",
    ),
    entry(
        "games-memory-victory-line",
        "All pairs found in { $time }. Moves { $moves }, accuracy { $acc }%, speed { $speed } pairs a minute, best streak { $best }.",
        "games",
    ),
    entry(
        "games-memory-bonus",
        "Time bonus: { $points } points.",
        "games",
    ),
    entry("games-memory-new-pb", "A new personal best!", "games"),
    entry(
        "games-memory-first-record",
        "Your first time on record.",
        "games",
    ),
    entry("games-memory-best", "Your best is { $time }.", "games"),
];
