//! Part 08 of the `ui-games` entries of the key registry (EPIC-087).

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-games` area (part 08).
pub const ENTRIES: &[KeyEntry] = &[
    entry("games-quiz-complete", "Quiz Grid complete", "games"),
    entry(
        "games-quiz-debrief",
        "Accuracy: { $pct }% ({ $won } won, { $missed } missed)  -  Points: { $points }  -  Due/weak items: { $due }",
        "games",
    ),
    entry(
        "games-quiz-cell-header",
        "{ $category } - { $tier } pts",
        "games",
    ),
    entry(
        "games-quiz-correct-hint",
        "Awards points for this cell.",
        "games",
    ),
    entry(
        "games-quiz-missed-hint",
        "Marks this cell for post-round drill.",
        "games",
    ),
    entry(
        "games-quiz-reveal-hint",
        "Reveals the reference answer.",
        "games",
    ),
    entry("games-quiz-cell-won", "{ $tier } [Won]", "games"),
    entry("games-quiz-cell-missed", "{ $tier } [Missed]", "games"),
    entry(
        "games-quiz-open-hint",
        "Opens this Quiz Grid challenge.",
        "games",
    ),
    entry("games-match-filter-least", "Least familiar", "games"),
    entry("games-match-entire-vault", "Entire vault", "games"),
    entry("games-match-scope", "Scope", "games"),
    entry("games-match-scope-aria", "Match scope", "games"),
    entry(
        "games-match-filter-hint",
        "Orders which vault pairs are prioritized for Match rounds.",
        "games",
    ),
    entry("games-match-pairs-option", "{ $count } pairs", "games"),
    entry(
        "games-match-pairs-hint",
        "Sets how many pairs are dealt into each round.",
        "games",
    ),
    entry("games-match-available", "{ $count } available", "games"),
    entry(
        "games-match-loading",
        "Loading flashcards and questions from your vault...",
        "games",
    ),
    entry(
        "games-match-load-error",
        "Could not load Match pairs",
        "games",
    ),
    entry(
        "games-match-empty-title",
        "Not enough cards or questions to match",
        "games",
    ),
    entry(
        "games-match-empty-body",
        "Match mode needs at least 2 flashcards or questions with both a prompt and an answer in the selected scope.",
        "games",
    ),
    entry("games-match-use-vault", "Use entire vault", "games"),
    entry(
        "games-match-use-vault-hint",
        "Switches Match scope to include every stack in this vault.",
        "games",
    ),
    entry("games-match-create-item", "Create an item", "games"),
    entry(
        "games-match-create-item-hint",
        "Opens the dialog to add a new flashcard or question.",
        "games",
    ),
    entry(
        "games-match-pairs-hud",
        "Pairs: { $matched }/{ $total }",
        "games",
    ),
    entry("games-match-exit", "Exit", "games"),
    entry("games-match-exit-hint", "Leaves Match mode.", "games"),
];
