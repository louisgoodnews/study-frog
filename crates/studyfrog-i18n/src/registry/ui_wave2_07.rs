//! Wave 2 key registry entries, part 7: games/setup notices and classroom validation errors.

use super::KeyEntry;
use crate::registry::entry;

/// Wave 2 registry entries, part 7.
pub const ENTRIES: &[KeyEntry] = &[
    entry("games-blitz-learned", "{ $n ->", "ui-games"),
    entry("games-blitz-excluded", "{ $n ->", "ui-games"),
    entry(
        "games-blitz-ready",
        "Blitz ready: { $learned } ({ $excluded }).",
        "ui-games",
    ),
    entry(
        "games-case-score-save-failed",
        "The case's score was not saved: { $error }",
        "ui-games",
    ),
    entry(
        "games-math-need-work",
        "Work a row, or type the answer, first.",
        "ui-games",
    ),
    entry(
        "games-memory-need-cards-inbox",
        "The inbox needs at least two cards to play.",
        "ui-games",
    ),
    entry(
        "games-memory-need-cards-stack",
        "The stack { $stack } needs at least two cards to play.",
        "ui-games",
    ),
    entry(
        "games-mock-saved-note",
        "The exam was saved as a note: { $path }",
        "ui-games",
    ),
    entry(
        "games-mock-save-failed",
        "The exam could not be saved: { $error }",
        "ui-games",
    ),
    entry(
        "games-exam-result-line",
        "Exam: { $percent } % ({ $grade }), { $passed }",
        "ui-games",
    ),
    entry(
        "games-exam-grade-failed",
        "Could not grade the exam: { $error }",
        "ui-games",
    ),
    entry(
        "games-match-save-failed",
        "The round was not saved: { $error }",
        "ui-games",
    ),
    entry("games-sched-need-title", "Enter an exam title.", "ui-games"),
    entry(
        "games-sched-bad-date",
        "Date must look like 2026-12-20.",
        "ui-games",
    ),
    entry(
        "games-sched-bad-weeks",
        "Preparation weeks must be a positive whole number.",
        "ui-games",
    ),
    entry(
        "ui-agent-classroom-need-say",
        "Type a question or comment first.",
        "ui-agent",
    ),
    entry(
        "ui-agent-classroom-no-user-speak",
        "This session has no user to speak for.",
        "ui-agent",
    ),
    entry(
        "ui-agent-classroom-need-session",
        "Start a session first.",
        "ui-agent",
    ),
    entry(
        "ui-agent-classroom-need-group-msg",
        "Type a message to your group first.",
        "ui-agent",
    ),
    entry(
        "ui-agent-classroom-need-group-task",
        "Open a group task first.",
        "ui-agent",
    ),
    entry(
        "ui-agent-classroom-group-member-only",
        "Only a member of a group task can write to its group.",
        "ui-agent",
    ),
    entry(
        "ui-agent-classroom-need-task",
        "Open a task first.",
        "ui-agent",
    ),
    entry(
        "ui-agent-classroom-no-user-turn-in",
        "This session has no user to turn in for.",
        "ui-agent",
    ),
    entry(
        "ui-agent-classroom-not-yours-turn-in",
        "This task is not yours to turn in.",
        "ui-agent",
    ),
    entry(
        "ui-agent-classroom-already-turned-in",
        "This answer is already turned in.",
        "ui-agent",
    ),
    entry(
        "ui-agent-classroom-need-draft",
        "Write your answer before you turn it in.",
        "ui-agent",
    ),
    entry(
        "ui-agent-classroom-no-user-grade",
        "This session has no user to grade.",
        "ui-agent",
    ),
    entry(
        "ui-agent-classroom-not-yours-grade",
        "This task is not yours to grade.",
        "ui-agent",
    ),
    entry(
        "ui-agent-classroom-turn-in-first",
        "Turn in your answer before the teacher grades it.",
        "ui-agent",
    ),
    entry(
        "ui-agent-classroom-already-graded",
        "This answer is already graded.",
        "ui-agent",
    ),
];
