//! Wave 3 key registry entries, part 4: editor validation, folders, items, and calendar modes.

use super::KeyEntry;
use crate::registry::entry;

/// Wave 3 registry entries, part 4.
pub const ENTRIES: &[KeyEntry] = &[
    entry(
        "ui-editor-val-empty-title",
        "the title must not be empty",
        "ui-editor",
    ),
    entry("ui-editor-val-field-title", "the title", "ui-editor"),
    entry("ui-editor-val-field-desc", "the description", "ui-editor"),
    entry(
        "ui-editor-val-single-line",
        "{ $what } must be a single line without control characters",
        "ui-editor",
    ),
    entry("ui-editor-val-field-tag", "a tag", "ui-editor"),
    entry(
        "ui-editor-conflict-flush",
        "The file changed outside StudyFrog. Use Reload from disk or Keep mine first.",
        "ui-editor",
    ),
    entry(
        "ui-editor-learn-need-name",
        "give the mode a name",
        "ui-editor",
    ),
    entry(
        "ui-editor-learn-need-start",
        "the graph has no start node",
        "ui-editor",
    ),
    entry(
        "library-search-query-too-complex",
        "That query is more than the fields can show, so they keep their old values.",
        "ui-folders",
    ),
    entry("folders-kind-folder", "Folder", "ui-folders"),
    entry("folders-kind-image", "Image", "ui-folders"),
    entry("ui-items-roadmap-zoom-weeks", "Weeks", "ui-items"),
    entry("ui-items-roadmap-zoom-months", "Months", "ui-items"),
    entry("ui-items-roadmap-zoom-quarters", "Quarters", "ui-items"),
    entry("ui-items-tab-backlog", "Backlog", "ui-items"),
    entry("ui-items-tab-roadmap", "Roadmap", "ui-items"),
    entry("calendar-mode-month", "Month", "ui-calendar"),
    entry("calendar-mode-week", "Week", "ui-calendar"),
    entry("calendar-mode-day", "Day", "ui-calendar"),
    entry(
        "calendar-reviews-past-day",
        "Choose today or a later day.",
        "ui-calendar",
    ),
];
