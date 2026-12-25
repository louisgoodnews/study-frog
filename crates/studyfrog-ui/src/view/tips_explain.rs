//! Catalogue keys for the hover tooltip explanations (STORY-0169, EPIC-087).

#[path = "tips_cache.rs"]
mod tips_cache;
pub(super) use self::tips_cache::{cached, intern_static};

/// What each icon button and rail entry explains, as `(English name, explanation i18n key, title i18n key)`.
pub(super) const EXPLAIN_KEYS: &[(&str, &str, &str)] = &[
    (
        "Show or hide the sidebar",
        "ui-tips-explain-sidebar",
        "shell-sidebar-hint",
    ),
    (
        "Switch vault",
        "ui-tips-explain-vault",
        "shell-vault-switch-hint",
    ),
    (
        "Help for this screen (F1)",
        "ui-tips-explain-help-screen",
        "shell-help-hint",
    ),
    (
        "Profile and vault",
        "ui-tips-explain-profile",
        "shell-profile-hint",
    ),
    (
        "Application settings",
        "ui-tips-explain-app-settings",
        "shell-settings-hint",
    ),
    (
        "Notifications",
        "ui-tips-explain-notifications",
        "shell-notifications-hint",
    ),
    (
        "Back (Alt+Left)",
        "ui-tips-explain-back",
        "shell-history-back-hint",
    ),
    (
        "Forward (Alt+Right)",
        "ui-tips-explain-forward",
        "shell-history-forward-hint",
    ),
    ("Focus timer", "ui-tips-explain-timer", "ui-misc-focus-tip"),
    ("History", "ui-tips-explain-history", "shell-history-button"),
    (
        "Zen mode (Ctrl+Shift+F)",
        "ui-tips-explain-zen",
        "shell-zen-hint",
    ),
    ("Close", "ui-tips-explain-close", "ui-modals-close"),
    (
        "Dismiss notification",
        "ui-tips-explain-dismiss",
        "ui-modals-toast-dismiss-a11y",
    ),
    ("Home", "ui-tips-explain-home", "shell-burger-home-title"),
    (
        "Folders",
        "ui-tips-explain-folders",
        "shell-burger-folders-title",
    ),
    ("Items", "ui-tips-explain-items", "shell-sidebar-items"),
    (
        "Rehearse",
        "ui-tips-explain-rehearse",
        "shell-burger-rehearse-title",
    ),
    ("Match", "ui-tips-explain-match", "setup-mode-match"),
    (
        "Classroom",
        "ui-tips-explain-classroom",
        "ui-agent-classroom-headline",
    ),
    (
        "Calendar",
        "ui-tips-explain-calendar",
        "shell-burger-calendar-title",
    ),
    (
        "Homework",
        "ui-tips-explain-homework",
        "shell-burger-homework-title",
    ),
    ("Board", "ui-tips-explain-board", "shell-burger-board-title"),
    (
        "Reports",
        "ui-tips-explain-reports",
        "shell-burger-reports-title",
    ),
    ("Diary", "ui-tips-explain-diary", "shell-burger-diary-title"),
    (
        "Achievements",
        "ui-tips-explain-achievements",
        "shell-burger-achievements-title",
    ),
    ("Graph", "ui-tips-explain-graph", "shell-screen-graph"),
    (
        "Canvas",
        "ui-tips-explain-canvas",
        "ui-editor-learn-canvas-heading",
    ),
    (
        "Assistant",
        "ui-tips-explain-assistant",
        "ui-agent-headline",
    ),
    (
        "Prompts",
        "ui-tips-explain-prompts",
        "shell-burger-prompts-title",
    ),
    (
        "Console",
        "ui-tips-explain-console",
        "shell-burger-console-title",
    ),
    (
        "Settings",
        "ui-tips-explain-settings",
        "shell-burger-settings-title",
    ),
    ("Help", "ui-tips-explain-help", "shell-burger-help-title"),
];
