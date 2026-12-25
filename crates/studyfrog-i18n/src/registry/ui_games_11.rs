//! Part 11 of the `ui-games` entries of the key registry (EPIC-087).

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-games` area (part 11).
pub const ENTRIES: &[KeyEntry] = &[
    entry(
        "games-memory-found-in",
        "All pairs found in { $time }.",
        "games",
    ),
    entry("games-memory-complete", "Memory game complete", "games"),
    entry("games-memory-play-again", "Play again", "games"),
    entry(
        "games-memory-play-again-hint",
        "Shuffles the same cards into a new game.",
        "games",
    ),
    entry(
        "games-memory-close-summary-hint",
        "Closes the summary and keeps the finished board.",
        "games",
    ),
    entry(
        "games-memory-for-stack",
        "Memory game for { $title }",
        "games",
    ),
    entry(
        "games-memory-for-stack-hint",
        "Plays a memory game with the cards of this stack, with the timing chosen in Rehearse.",
        "games",
    ),
    entry(
        "games-mock-loading",
        "Writing the exam. This can take a while with a local model.",
        "games",
    ),
    entry(
        "games-mock-judging",
        "Grading your answers with the local model. This can take a while.",
        "games",
    ),
    entry("games-mock-close", "Close exam", "games"),
    entry(
        "games-mock-close-hint",
        "Closes the exam and returns to the setup.",
        "games",
    ),
    entry(
        "games-mock-no-pdfs",
        "No readable PDF is in the vault. Add the lecture slides as PDF files, then try again.",
        "games",
    ),
    entry(
        "games-mock-choose-pdf",
        "Choose the lecture PDF to make the exam from.",
        "games",
    ),
    entry(
        "games-mock-from-slide-hint",
        "Configure formats and make an exam from { $path }.",
        "games",
    ),
    entry("games-mock-gap-aria", "Question { $q } gap { $g }", "games"),
    entry(
        "games-mock-choice-aria",
        "Question { $q }: { $tag }. { $opt }",
        "games",
    ),
    entry("games-mock-select-all", "Select all that apply.", "games"),
    entry("games-mock-time-left", "Time left { $time }", "games"),
    entry("games-mock-two-min", "Two minutes left", "games"),
    entry("games-mock-ten-min", "Ten minutes left", "games"),
    entry(
        "games-mock-locked",
        "Submitted. Your answers are locked until the result is shown.",
        "games",
    ),
    entry("games-mock-finish", "Finish and grade", "games"),
    entry(
        "games-mock-finish-hint",
        "Grades every answer and shows the grade with the review. The exam also ends when the time runs out.",
        "games",
    ),
    entry(
        "games-mock-q-meta",
        "{ $num }. ({ $points } points, { $topic })",
        "games",
    ),
    entry(
        "games-mock-answer-aria",
        "Answer { $q }: { $format }",
        "games",
    ),
    entry("games-mock-saved-as", "Saved as { $path }", "games"),
    entry(
        "games-mock-summary",
        "{ $questions } questions, { $minutes } minutes, { $points } points: { $model } from the model, { $templates } from the notes' templates.",
        "games",
    ),
    entry(
        "games-mock-short-notes",
        "The notes supplied { $supplied } of the { $wanted } questions asked for. Add more definitions, formulas or cases to the notes to fill it.",
        "games",
    ),
];
