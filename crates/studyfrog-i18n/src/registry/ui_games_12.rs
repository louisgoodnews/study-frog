//! Part 12 of the `ui-games` entries of the key registry (EPIC-087).

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-games` area (part 12).
pub const ENTRIES: &[KeyEntry] = &[
    entry(
        "games-mock-rejected",
        "{ $count } questions were left out because the notes do not support them.",
        "games",
    ),
    entry("games-mock-ref-answers", "Reference answers", "games"),
    entry(
        "games-mock-points-to-make",
        "Points to make: { $rubric }",
        "games",
    ),
    entry("games-mock-start", "Start the exam", "games"),
    entry(
        "games-mock-start-hint",
        "Starts writing the answers. Each answer is graded against its question's points.",
        "games",
    ),
    entry("games-mock-save", "Save as note", "games"),
    entry(
        "games-mock-save-hint",
        "Saves the exam into the stack as a note, with its reference answers.",
        "games",
    ),
    entry("games-mock-hide-refs", "Hide reference answers", "games"),
    entry("games-mock-show-refs", "Show reference answers", "games"),
    entry(
        "games-mock-toggle-refs-hint",
        "Shows or hides the reference answers and their points.",
        "games",
    ),
    entry("games-mock-eng-obj", "{ $count } objective", "games"),
    entry("games-mock-eng-model", "{ $count } by local model", "games"),
    entry(
        "games-mock-eng-overlap",
        "{ $count } by word overlap (no local model selected, so phrasing differences can be marked missing)",
        "games",
    ),
    entry("games-mock-graded", "Graded: { $parts }.", "games"),
    entry("games-mock-pass-mark", "Pass mark", "games"),
    entry(
        "games-mock-pass-mark-hint",
        "The share of the points needed to pass. Below it the grade is 5.0.",
        "games",
    ),
    entry("games-mock-badge-obj", "Objective", "games"),
    entry("games-mock-badge-overlap", "Word overlap", "games"),
    entry(
        "games-mock-total",
        "{ $earned } / { $possible } points · { $pct } % · Grade { $grade } ({ $word })",
        "games",
    ),
    entry(
        "games-mock-not-counted",
        "{ $count } question(s) not counted: no rubric point of them could be checked by word overlap.",
        "games",
    ),
    entry("games-mock-by-format", "By format", "games"),
    entry("games-mock-by-topic", "By topic", "games"),
];
