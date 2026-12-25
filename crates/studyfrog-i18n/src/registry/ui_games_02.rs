//! Part 02 of the `ui-games` entries of the key registry (EPIC-087).

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-games` area (part 02).
pub const ENTRIES: &[KeyEntry] = &[
    entry(
        "games-mcq-submit-hint",
        "Submits your answer to this question.",
        "games",
    ),
    entry(
        "games-mcq-select-prompt",
        "Select a choice to submit",
        "games",
    ),
    entry("games-mcq-correct", "Correct!", "games"),
    entry("games-mcq-incorrect", "Incorrect", "games"),
    entry("games-mcq-next", "Next question", "games"),
    entry("games-mcq-next-hint", "Goes to the next question.", "games"),
    entry("games-mcq-report-title", "Exam Report", "games"),
    entry("games-score-colon", "Score: { $value }", "games"),
    entry("games-passed", "Passed", "games"),
    entry("games-not-passed", "Not passed", "games"),
    entry("games-mcq-restart", "Restart Exam", "games"),
    entry(
        "games-mcq-restart-hint",
        "Starts the exam again from the beginning.",
        "games",
    ),
    entry("games-mcq-no-questions", "No questions active.", "games"),
    entry("games-mcq-title", "Distractor Exam", "games"),
    entry("games-mcq-choose-hint", "Chooses this answer.", "games"),
    entry("games-review", "Review", "games"),
    entry("games-exam-stopped", "Exam stopped", "games"),
    entry("games-exam-finished", "Exam finished", "games"),
    entry("games-back-to-setup", "Back to setup", "games"),
    entry(
        "games-exam-back-hint",
        "Goes back to the setup of the run.",
        "games",
    ),
    entry(
        "games-exam-stopped-note",
        "You stopped the exam, so it is not graded. Your answers are kept in the run's history.",
        "games",
    ),
    entry(
        "games-exam-grade-error",
        "The exam could not be graded: { $error }",
        "games",
    ),
    entry("games-exam-grading", "Grading…", "games"),
    entry(
        "games-exam-compared",
        "{ $scored } of { $given } answers compared",
        "games",
    ),
    entry(
        "games-exam-summary-line",
        "{ $answered } of { $items } items answered  ·  60 % needed to pass  ·  compared by { $engine }",
        "games",
    ),
    entry("games-exam-not-loaded", "(not loaded)", "games"),
    entry(
        "games-exam-your-answer",
        "Your answer: { $answer }",
        "games",
    ),
    entry(
        "games-exam-not-answered",
        "Not answered (counts 0)",
        "games",
    ),
];
