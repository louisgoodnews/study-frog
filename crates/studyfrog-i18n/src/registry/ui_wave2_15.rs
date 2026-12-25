//! Wave 2 key registry entries, part 15: editor, graph, and learn-editor errors.

use super::KeyEntry;
use crate::registry::entry;

/// Wave 2 registry entries, part 15.
pub const ENTRIES: &[KeyEntry] = &[
    entry(
        "ui-editor-link-missing",
        "No item is titled \"{ $target }\".",
        "ui-editor",
    ),
    entry(
        "ui-editor-link-failed",
        "Could not follow the link: { $error }",
        "ui-editor",
    ),
    entry(
        "ui-editor-open-failed",
        "Could not open it: { $error }",
        "ui-editor",
    ),
    entry(
        "ui-editor-format-fit-failed",
        "Could not read the format fit: { $error }",
        "ui-editor",
    ),
    entry(
        "ui-editor-backlinks-failed",
        "Could not find links: { $error }",
        "ui-editor",
    ),
    entry(
        "ui-editor-graph-load-failed",
        "Could not load the graph: { $error }",
        "ui-editor",
    ),
    entry(
        "ui-editor-learn-need-save-report",
        "Save the mode before its report can be read.",
        "ui-editor",
    ),
    entry(
        "ui-editor-learn-report-failed",
        "Could not read the report: { $error }",
        "ui-editor",
    ),
    entry(
        "ui-editor-learn-list-failed",
        "Could not list the modes: { $error }",
        "ui-editor",
    ),
    entry(
        "ui-editor-learn-open-failed",
        "Could not open the mode: { $error }",
        "ui-editor",
    ),
    entry(
        "ui-editor-learn-fix-first",
        "Not saved: fix the points listed below first.",
        "ui-editor",
    ),
    entry(
        "ui-editor-learn-need-save-run",
        "Save the mode before it can run.",
        "ui-editor",
    ),
];
