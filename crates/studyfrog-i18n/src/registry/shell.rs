//! The `shell` entries of the key registry, part 1 (TASK-0373). Generated from `locales/en`.

use super::{KeyEntry, entry};

/// Registry entries of the `shell` area, part 1.
pub const SHELL: &[KeyEntry] = &[
    entry("shell-sidebar-hint", "Show or hide the sidebar", "shell"),
    entry("shell-vault-switch-hint", "Switch vault", "shell"),
    entry("shell-vault-open-hint", "Open vault: { $root }", "shell"),
    entry("shell-help-hint", "Help for this screen (F1)", "shell"),
    entry("shell-profile-hint", "Profile and vault", "shell"),
    entry("shell-settings-hint", "Application settings", "shell"),
    entry("shell-notifications-hint", "Notifications", "shell"),
    entry("shell-zen-hint", "Zen mode (Ctrl+Shift+F)", "shell"),
    entry("shell-history-back-hint", "Back (Alt+Left)", "shell"),
    entry("shell-history-forward-hint", "Forward (Alt+Right)", "shell"),
    entry("shell-history-button", "History", "shell"),
    entry("shell-window-exit-hint", "Exit StudyFrog", "shell"),
    entry("shell-window-restore-hint", "Restore window size", "shell"),
    entry("shell-window-maximize-hint", "Maximize window", "shell"),
    entry("shell-window-minimize-hint", "Minimize window", "shell"),
    entry(
        "create-long-back-hint",
        "This answer is too long for a card. A question may suit it better.",
        "create",
    ),
    entry(
        "create-long-reference-hint",
        "This reference answer is too long for a question. A card may suit it better.",
        "create",
    ),
    entry(
        "summary-format-suggestion",
        "Converted items were more accurate as a { $to }: { $converted } % right on the first try over { $converted-count } tries, against { $original } % over { $original-count } as a { $from }.",
        "summary",
    ),
    entry("summary-format-card", "card", "summary"),
    entry("summary-format-question", "question", "summary"),
];
