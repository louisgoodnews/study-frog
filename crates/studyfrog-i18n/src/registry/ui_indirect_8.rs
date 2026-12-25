//! Indirect and plural UI registry entries, part 8 (EPIC-087).

use super::KeyEntry;
use crate::registry::entry;

/// Registry entries of indirect and plural UI strings, part 8.
pub const ENTRIES: &[KeyEntry] = &[
    entry("ui-misc-console-script-text-a11y", "Script text", "ui-misc"),
    entry("ui-misc-console-error-end", "at the end", "ui-misc"),
    entry("ui-misc-console-error-line", "line { $line }", "ui-misc"),
    entry(
        "ui-misc-console-error-detail",
        "{ $where }: { $message }",
        "ui-misc",
    ),
    entry(
        "ui-misc-console-line-plain",
        "{ $time }s  { $text }",
        "ui-misc",
    ),
    entry(
        "ui-misc-console-line-command",
        "{ $time }s  › { $text }",
        "ui-misc",
    ),
    entry(
        "ui-misc-console-line-error",
        "{ $time }s  error: { $text }",
        "ui-misc",
    ),
    entry(
        "ui-misc-console-line-event",
        "{ $time }s  event { $text }",
        "ui-misc",
    ),
    entry(
        "ui-misc-console-line-script",
        "{ $time }s  + { $text }",
        "ui-misc",
    ),
    entry(
        "ui-misc-console-line-stdout",
        "{ $time }s  stdout: { $text }",
        "ui-misc",
    ),
    entry(
        "ui-misc-console-line-stderr",
        "{ $time }s  stderr: { $text }",
        "ui-misc",
    ),
    entry("ui-misc-prompts-exported", "{ $n ->", "ui-misc"),
    entry(
        "ui-misc-prompts-not-text",
        "{ $name } is not a text file. For a PDF, copy its text into a .txt file first.",
        "ui-misc",
    ),
    entry(
        "ui-misc-prompts-file-empty",
        "{ $name } is empty.",
        "ui-misc",
    ),
    entry(
        "ui-misc-run-progress-base",
        "{ $done } done · { $open } left",
        "ui-misc",
    ),
    entry("ui-misc-run-progress-repeats", "{ $n ->", "ui-misc"),
    entry("ui-misc-clock-one-min", "One minute left", "ui-misc"),
    entry("ui-misc-clock-ten-sec", "Ten seconds left", "ui-misc"),
    entry("ui-misc-clock-time-used", "Time used { $time }", "ui-misc"),
    entry(
        "ui-misc-run-time-line",
        "{ $pacing }, used { $used }",
        "ui-misc",
    ),
];
