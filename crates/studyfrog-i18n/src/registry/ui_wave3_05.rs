//! Wave 3 key registry entries, part 5: settings tabs and console/studio messages.

use super::KeyEntry;
use crate::registry::entry;

/// Wave 3 registry entries, part 5.
pub const ENTRIES: &[KeyEntry] = &[
    entry("ui-settings-tab-general", "General", "ui-settings"),
    entry(
        "ui-settings-tab-study",
        "Study and scheduling",
        "ui-settings",
    ),
    entry("ui-settings-tab-rehearsal", "Rehearsal", "ui-settings"),
    entry("ui-settings-tab-answers", "Answers and AI", "ui-settings"),
    entry(
        "ui-settings-tab-diary",
        "Diary and reflections",
        "ui-settings",
    ),
    entry("ui-settings-tab-data", "Data", "ui-settings"),
    entry("ui-misc-studio-opened", "Opened { $path }", "ui-misc"),
    entry(
        "ui-misc-studio-open-failed",
        "Failed to open { $path }: { $error }",
        "ui-misc",
    ),
    entry(
        "ui-misc-studio-saved",
        "Saved script to { $path }",
        "ui-misc",
    ),
    entry(
        "ui-misc-studio-save-failed",
        "Failed to save script: { $error }",
        "ui-misc",
    ),
    entry("ui-misc-studio-result", "Result: { $value }", "ui-misc"),
    entry(
        "ui-misc-studio-error",
        "Script error: { $error }",
        "ui-misc",
    ),
    entry("ui-misc-jobs-reading", "Reading the jobs…", "ui-misc"),
    entry("ui-misc-console-cut", "… (cut)", "ui-misc"),
    entry("ui-misc-console-script-finished", "finished", "ui-misc"),
    entry(
        "ui-misc-console-script-timeout",
        "ran over its timeout",
        "ui-misc",
    ),
    entry(
        "ui-misc-console-script-failed",
        "failed (exit code { $code })",
        "ui-misc",
    ),
    entry(
        "ui-misc-console-script-line",
        "script { $job } { $how }",
        "ui-misc",
    ),
];
