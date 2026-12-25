//! Part 06 of the `ui-games` entries of the key registry (EPIC-087).

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-games` area (part 06).
pub const ENTRIES: &[KeyEntry] = &[
    entry("games-companion-unlock-hint", "Unlock: { $hint }", "games"),
    entry("games-encode-worked-cue", "Worked cue", "games"),
    entry(
        "games-encode-self-explain",
        "Self-explanation prompt",
        "games",
    ),
    entry("games-encode-concept-chunk", "Concept chunk", "games"),
    entry(
        "games-encode-title",
        "Initial Learning (PracticeOnly)",
        "games",
    ),
    entry("games-encode-skip", "Skip to Active Recall", "games"),
    entry(
        "games-encode-skip-hint",
        "Closes Initial Learning immediately so you stay in control.",
        "games",
    ),
    entry(
        "games-encode-progress",
        "Item { $current } of { $total } - { $scaffold }",
        "games",
    ),
    entry("games-encode-preview", "Preview full answer", "games"),
    entry(
        "games-encode-preview-hint",
        "Shows the full reference explanation before testing recall.",
        "games",
    ),
    entry("games-encode-test-gate", "Test recall at gate", "games"),
    entry(
        "games-encode-test-gate-hint",
        "Hides the scaffold and checks unassisted recall.",
        "games",
    ),
    entry(
        "games-encode-gate-prompt",
        "Retrieval gate: recall the answer without the scaffold.",
        "games",
    ),
    entry("games-encode-recalled", "Recalled", "games"),
    entry(
        "games-encode-recalled-hint",
        "Marks this item as recalled at the gate.",
        "games",
    ),
    entry("games-missed", "Missed", "games"),
    entry(
        "games-encode-missed-hint",
        "Queues this item for targeted follow-up drill.",
        "games",
    ),
    entry("games-encode-reveal", "Reveal answer", "games"),
    entry(
        "games-encode-reveal-hint",
        "Checks your recalled answer against the reference.",
        "games",
    ),
    entry(
        "games-encode-complete",
        "Initial Learning complete",
        "games",
    ),
    entry(
        "games-encode-debrief",
        "Passed retrieval gate: { $recalled } / { $total } ({ $missed } missed, zero FSRS pollution).",
        "games",
    ),
    entry(
        "games-drill-missed",
        "Drill missed items ({ $count })",
        "games",
    ),
    entry(
        "games-encode-drill-hint",
        "Starts a targeted PracticeOnly drill on missed items.",
        "games",
    ),
    entry(
        "games-back-to-setup-hint",
        "Returns to rehearsal setup.",
        "games",
    ),
    entry("games-setup-encode", "Initial Learning (Encode)", "games"),
    entry(
        "games-setup-encode-hint",
        "Scaffolds unseen or low-familiarity items with worked cues, then checks recall at a gate (PracticeOnly).",
        "games",
    ),
    entry("games-survival-title", "Survival (3 Hearts)", "games"),
    entry(
        "games-setup-survival-hint",
        "Due-prioritized streak run with 3 hearts and a targeted debrief for missed items.",
        "games",
    ),
];
