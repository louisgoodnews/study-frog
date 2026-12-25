//! Part 03 of the `ui-games` entries of the key registry (EPIC-087).

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-games` area (part 03).
pub const ENTRIES: &[KeyEntry] = &[
    entry("games-exam-reference", "Reference: { $answer }", "games"),
    entry(
        "games-exam-unscored",
        "could not be compared (0 %)",
        "games",
    ),
    entry("games-exam-comparing", "comparing…", "games"),
    entry("games-sched-edit-title", "Edit exam schedule", "games"),
    entry("games-sched-new-title", "Schedule an exam", "games"),
    entry("games-sched-title-label", "Exam title", "games"),
    entry("games-sched-title-hint", "e.g. Diagnostik Klausur", "games"),
    entry("games-sched-date-label", "Exam date (YYYY-MM-DD)", "games"),
    entry("games-sched-window-label", "Preparation window", "games"),
    entry("games-sched-proposed", "StudyFrog proposed", "games"),
    entry(
        "games-sched-proposed-hint",
        "Calculates weeks automatically from your vault stats.",
        "games",
    ),
    entry("games-sched-custom", "Custom weeks", "games"),
    entry(
        "games-sched-custom-hint",
        "Sets the preparation interval in weeks yourself.",
        "games",
    ),
    entry(
        "games-sched-recommended",
        "Recommended: { $weeks } week(s)",
        "games",
    ),
    entry(
        "games-sched-attach-hint",
        "Attach stacks or items to calculate a recommended week window.",
        "games",
    ),
    entry("games-sched-weeks-label", "Weeks before exam", "games"),
    entry(
        "games-sched-material-label",
        "Linked study material",
        "games",
    ),
    entry(
        "games-sched-stack-hint",
        "Attaches or removes this stack from the exam schedule.",
        "games",
    ),
    entry("games-sched-preview-title", "Schedule preview", "games"),
    entry(
        "games-sched-no-blocks",
        "No study blocks generated yet.",
        "games",
    ),
    entry(
        "games-sched-preview-totals",
        "{ $days } study day(s), { $slots } scheduled item slots",
        "games",
    ),
    entry(
        "games-sched-block-line",
        "{ $date } - { $items } item(s) ({ $new } new, { $review } review)",
        "games",
    ),
    entry("games-sched-apply", "Apply schedule", "games"),
    entry(
        "games-sched-apply-hint",
        "Saves the exam and schedules its items across the window.",
        "games",
    ),
    entry("games-sched-preview-btn", "Preview", "games"),
    entry(
        "games-sched-preview-hint",
        "Recalculates the recommended window and daily blocks.",
        "games",
    ),
    entry(
        "games-sched-cancel-hint",
        "Closes the exam scheduler without saving.",
        "games",
    ),
    entry("games-sched-side-add", "+ Schedule exam", "games"),
];
