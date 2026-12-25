//! The `ui-misc` entries of the key registry, part 7 (EPIC-087).

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-misc` area (part 7).
pub const ENTRIES: &[KeyEntry] = &[
    entry("ui-misc-comments-title", "Card Comments", "ui-misc"),
    entry("ui-misc-comments-close", "Close (C)", "ui-misc"),
    entry("ui-misc-comments-close-hint", "Closes this (C).", "ui-misc"),
    entry(
        "ui-misc-comments-empty",
        "No comments on this card yet.",
        "ui-misc",
    ),
    entry(
        "ui-misc-comments-hint",
        "Add reflection or note… (Enter)",
        "ui-misc",
    ),
    entry("ui-misc-comments-add", "Add", "ui-misc"),
    entry("ui-misc-comments-add-hint", "Adds this comment.", "ui-misc"),
    entry(
        "ui-misc-slow-notice",
        "That one took { $factor } times as long as your usual answer in this run. A short break can help.",
        "ui-misc",
    ),
    entry("ui-misc-slow-hide", "Don't show this", "ui-misc"),
    entry(
        "ui-misc-slow-hide-hint",
        "Stops this message from showing again.",
        "ui-misc",
    ),
    entry("ui-misc-slow-setting-title", "Slow answers", "ui-misc"),
    entry(
        "ui-misc-slow-setting-toggle",
        "Say when an answer takes far longer than usual during a run",
        "ui-misc",
    ),
    entry(
        "ui-misc-slow-setting-desc",
        "At least twice the median of the run's earlier answers and five seconds more; a quiet line under the card.",
        "ui-misc",
    ),
    entry("ui-misc-run-mode-answer", "Type answers", "ui-misc"),
    entry("ui-misc-run-mode-exam", "Exam", "ui-misc"),
    entry("ui-misc-run-mode-flip", "Flip cards", "ui-misc"),
    entry("ui-misc-run-mode-match", "Match", "ui-misc"),
    entry("ui-misc-run-secs", "{ $secs } s", "ui-misc"),
    entry("ui-misc-run-progress-a11y", "Run progress", "ui-misc"),
    entry("ui-misc-run-comments", "{ $count ->", "ui-misc"),
    entry("ui-misc-run-edit", "Edit (Ctrl+E)", "ui-misc"),
    entry(
        "ui-misc-run-edit-hint",
        "Opens this for editing (Ctrl+E).",
        "ui-misc",
    ),
    entry("ui-misc-run-pause", "Pause (P)", "ui-misc"),
    entry(
        "ui-misc-run-pause-hint",
        "Pauses the timer and hides the question (P).",
        "ui-misc",
    ),
    entry("ui-misc-run-stop-exam", "Stop exam (not graded)", "ui-misc"),
    entry("ui-misc-run-stop", "Stop (Esc)", "ui-misc"),
    entry(
        "ui-misc-run-stop-hint",
        "Ends the run now and keeps what you answered.",
        "ui-misc",
    ),
    entry("ui-misc-vault-title", "Vaults", "ui-misc"),
    entry("ui-misc-vault-recent-count", "{ $count } recent", "ui-misc"),
    entry("ui-misc-vault-active", "Active", "ui-misc"),
    entry("ui-misc-vault-recent", "Recent vaults", "ui-misc"),
    entry("ui-misc-vault-open-other", "Open another vault…", "ui-misc"),
    entry(
        "ui-misc-vault-open-other-hint",
        "Pick a vault folder to open it.",
        "ui-misc",
    ),
    entry("ui-misc-vault-choose-folder", "Choose folder…", "ui-misc"),
    entry(
        "ui-misc-vault-choose-folder-hint",
        "Opens a dialog to pick a folder.",
        "ui-misc",
    ),
];
