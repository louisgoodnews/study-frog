//! The `ui-misc` entries of the key registry, part 6 (EPIC-087).

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-misc` area (part 6).
pub const ENTRIES: &[KeyEntry] = &[
    entry(
        "ui-misc-choice-correct",
        "{ $mark }{ $text } (correct)",
        "ui-misc",
    ),
    entry(
        "ui-misc-choice-wrong-picked",
        "{ $mark }{ $text } (wrong, and you chose it)",
        "ui-misc",
    ),
    entry("ui-misc-rating-again", "Again (1)", "ui-misc"),
    entry("ui-misc-rating-hard", "Hard (2)", "ui-misc"),
    entry("ui-misc-rating-good", "Good (3)", "ui-misc"),
    entry("ui-misc-rating-easy", "Easy (4)", "ui-misc"),
    entry("ui-misc-mark-easy", "Easy (E)", "ui-misc"),
    entry("ui-misc-mark-medium", "Medium (M)", "ui-misc"),
    entry("ui-misc-mark-difficult", "Difficult (D)", "ui-misc"),
    entry("ui-misc-run-paused", "Paused", "ui-misc"),
    entry(
        "ui-misc-run-paused-desc",
        "The timer is stopped and the question is hidden.",
        "ui-misc",
    ),
    entry("ui-misc-run-resume", "Resume (P)", "ui-misc"),
    entry(
        "ui-misc-run-resume-hint",
        "Starts the timer again (P).",
        "ui-misc",
    ),
    entry("ui-misc-score-correct", "Correct", "ui-misc"),
    entry("ui-misc-score-partial", "Partly right", "ui-misc"),
    entry("ui-misc-score-incorrect", "Not quite", "ui-misc"),
    entry(
        "ui-misc-score-line",
        "Your answer matched { $pct } %: { $verdict }. Suggested rating: { $rating }.",
        "ui-misc",
    ),
    entry(
        "ui-misc-score-engine",
        "Compared by: { $engine }",
        "ui-misc",
    ),
    entry(
        "ui-misc-score-missed",
        "{ $count } key point(s) were not covered.",
        "ui-misc",
    ),
    entry(
        "ui-misc-case-justification",
        "Your justification",
        "ui-misc",
    ),
    entry(
        "ui-misc-case-justification-hint",
        "explain why this choice",
        "ui-misc",
    ),
    entry("ui-misc-case-check", "Check my answer", "ui-misc"),
    entry(
        "ui-misc-case-check-hint",
        "Checks the choice and the justification against the case's rubric, then shows the answer.",
        "ui-misc",
    ),
    entry(
        "ui-misc-case-choice-valid",
        "Choice: the expected one",
        "ui-misc",
    ),
    entry(
        "ui-misc-case-choice-invalid",
        "Choice: not the expected one",
        "ui-misc",
    ),
    entry(
        "ui-misc-case-not-checked",
        "Not checked by word overlap",
        "ui-misc",
    ),
    entry("ui-misc-case-met", "Met", "ui-misc"),
    entry("ui-misc-case-missing", "Missing", "ui-misc"),
    entry("ui-misc-mark-row-label", "This item is:", "ui-misc"),
    entry(
        "ui-misc-run-show-answer-skip",
        "Show answer without answering (Space)",
        "ui-misc",
    ),
    entry("ui-misc-run-show-answer", "Show answer (Space)", "ui-misc"),
    entry("ui-misc-run-skip", "Skip (S)", "ui-misc"),
    entry("ui-misc-run-last-mark", "Last: { $mark }", "ui-misc"),
    entry("ui-misc-mark-word-difficult", "Difficult", "ui-misc"),
    entry("ui-misc-mark-word-medium", "Medium", "ui-misc"),
    entry("ui-misc-mark-word-easy", "Easy", "ui-misc"),
];
