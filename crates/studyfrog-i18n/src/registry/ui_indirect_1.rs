//! Indirect and plural UI registry entries, part 1 (EPIC-087).

use super::KeyEntry;
use crate::registry::entry;

/// Registry entries of indirect and plural UI strings, part 1.
pub const ENTRIES: &[KeyEntry] = &[
    entry("shell-screen-welcome", "Vault chooser", "shell"),
    entry("shell-screen-graph", "Graph", "shell"),
    entry("shell-sidebar-group-study", "Study", "shell"),
    entry("shell-sidebar-group-plan", "Plan", "shell"),
    entry("shell-sidebar-group-insight", "Insight", "shell"),
    entry("shell-sidebar-items", "Items", "shell"),
    entry("welcome-toast-title", "Set up your vault", "shell"),
    entry(
        "welcome-toast-detail",
        "Choose the folder StudyFrog keeps your notes in.",
        "shell",
    ),
    entry(
        "welcome-settings-error",
        "App settings not used: { $error }",
        "shell",
    ),
    entry(
        "welcome-need-vault-path",
        "Enter the path of a vault folder first.",
        "shell",
    ),
    entry(
        "welcome-open-failed",
        "Could not open the vault: { $error }",
        "shell",
    ),
    entry(
        "home-load-failed",
        "Could not read the home screen: { $error }",
        "home",
    ),
    entry("achievements-cat-streaks", "Streaks", "achievements"),
    entry("achievements-cat-ratings", "Ratings", "achievements"),
    entry("achievements-cat-mastery", "Mastery", "achievements"),
    entry(
        "achievements-check-failed",
        "Could not check achievements: { $error }",
        "achievements",
    ),
    entry(
        "setup-pacing-countdown-of",
        "Countdown of { $time }",
        "setup",
    ),
    entry("calendar-grid-more", "+{ $count } more", "ui-calendar"),
    entry(
        "calendar-week-duration-row",
        "{ $date } · { $minutes } min",
        "ui-calendar",
    ),
    entry("calendar-deadline-titled", "Due: { $title }", "ui-calendar"),
];
