//! Part 01 of the `ui-games` entries of the key registry (EPIC-087).

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-games` area (part 01).
pub const ENTRIES: &[KeyEntry] = &[
    entry("games-case-loading", "Reading the case studies…", "games"),
    entry(
        "games-case-progress",
        "Case { $current } of { $total }",
        "games",
    ),
    entry("games-your-justification", "Your justification", "games"),
    entry(
        "games-case-justification-hint",
        "Why this choice? Name the points the case turns on.",
        "games",
    ),
    entry("games-case-check", "Check my answer", "games"),
    entry(
        "games-case-check-hint",
        "Scores the choice and the justification against the case's rubric.",
        "games",
    ),
    entry("games-case-next", "Next case", "games"),
    entry(
        "games-case-next-hint",
        "Goes on to the next case of this stack.",
        "games",
    ),
    entry(
        "games-case-checking",
        "The local model is checking the justification…",
        "games",
    ),
    entry("games-case-close", "Close case studies", "games"),
    entry(
        "games-case-close-hint",
        "Closes the case studies and returns to the setup.",
        "games",
    ),
    entry("games-case-solid", "Solid decision", "games"),
    entry("games-case-partial", "Partial match", "games"),
    entry(
        "games-case-alt-proc",
        "Alternative procedure recommended",
        "games",
    ),
    entry("games-case-needs-more", "Needs more justification", "games"),
    entry(
        "games-case-choice-expected",
        "Choice: the expected one",
        "games",
    ),
    entry(
        "games-case-choice-unexpected",
        "Choice: not the expected one",
        "games",
    ),
    entry(
        "games-case-checked-model",
        "Checked by the local model.",
        "games",
    ),
    entry(
        "games-case-checked-overlap",
        "Checked by word overlap, without a model.",
        "games",
    ),
    entry("games-case-met", "Met", "games"),
    entry("games-case-missing", "Missing", "games"),
    entry("games-exam-submit", "Submit and lock answer", "games"),
    entry(
        "games-exam-case-instruction",
        "Name your choice and justify it in your written answer.",
        "games",
    ),
    entry(
        "games-exam-justification-hint",
        "explain why this choice",
        "games",
    ),
    entry("games-exam-answer-hint", "write your answer", "games"),
    entry("games-exam-submit-hint", "Submits your answer.", "games"),
    entry(
        "games-exam-cannot-skip",
        "Write an answer to submit it; you cannot skip an item.",
        "games",
    ),
    entry(
        "games-exam-progress",
        "{ $done } of { $total } answered",
        "games",
    ),
];
