//! Wave 2 key registry entries, part 9: run, chrome search, console, jobs, help, and poll notices.

use super::KeyEntry;
use crate::registry::entry;

/// Wave 2 registry entries, part 9.
pub const ENTRIES: &[KeyEntry] = &[
    entry(
        "ui-misc-run-compare-failed",
        "Could not compare your answer: { $error }",
        "ui-misc",
    ),
    entry(
        "ui-misc-run-exam-compare-failed",
        "Could not compare an answer; it counts 0: { $error }",
        "ui-misc",
    ),
    entry(
        "ui-misc-run-rerate-failed",
        "Could not change the rating: { $error }",
        "ui-misc",
    ),
    entry(
        "ui-misc-run-format-fit-failed",
        "Could not read the format comparison: { $error }",
        "ui-misc",
    ),
    entry(
        "ui-misc-run-save-step-failed",
        "Could not save your progress: { $error }",
        "ui-misc",
    ),
    entry(
        "ui-misc-run-start-failed",
        "Could not start the run: { $error }",
        "ui-misc",
    ),
    entry(
        "ui-misc-run-load-item-failed",
        "Could not load an item: { $error }",
        "ui-misc",
    ),
    entry(
        "ui-misc-run-item-unloaded",
        "(this item could not be loaded: { $error })",
        "ui-misc",
    ),
    entry(
        "ui-misc-search-failed",
        "Search failed: { $error }",
        "ui-misc",
    ),
    entry(
        "ui-misc-console-exported",
        "The console log was written to { $path }.",
        "ui-misc",
    ),
    entry(
        "ui-misc-console-export-failed",
        "Could not write the console log: { $error }",
        "ui-misc",
    ),
    entry(
        "ui-misc-jobs-load-failed",
        "Could not read the jobs: { $error }",
        "ui-misc",
    ),
    entry(
        "ui-misc-jobs-saved",
        "Saved. The new settings apply from the next run.",
        "ui-misc",
    ),
    entry(
        "ui-misc-jobs-need-name-script",
        "A new job needs a name and a script.",
        "ui-misc",
    ),
    entry(
        "ui-misc-jobs-duplicate",
        "A job called { $name } already exists.",
        "ui-misc",
    ),
    entry(
        "ui-misc-jobs-added",
        "Added. Set its schedule or events, then save.",
        "ui-misc",
    ),
    entry(
        "ui-misc-help-need-vault",
        "Open a vault first: your own help pages are kept in it.",
        "ui-misc",
    ),
    entry("ui-misc-help-default-page-name", "My page", "ui-misc"),
    entry("ui-misc-help-fallback-title", "Page", "ui-misc"),
    entry("ui-misc-help-copy-name", "{ $title } (my copy)", "ui-misc"),
    entry("ui-misc-help-saved", "Saved \"{ $name }\".", "ui-misc"),
    entry("ui-misc-help-deleted", "The page was deleted.", "ui-misc"),
    entry(
        "ui-misc-help-delete-failed",
        "The page could not be deleted: { $error }",
        "ui-misc",
    ),
    entry(
        "ui-misc-help-unknown-link",
        "No help page is called \"{ $target }\".",
        "ui-misc",
    ),
    entry(
        "ui-misc-help-load-failed",
        "Your help pages could not be read: { $error }",
        "ui-misc",
    ),
    entry(
        "ui-misc-poll-failed",
        "Checking the vault failed: { $error }",
        "ui-misc",
    ),
];
