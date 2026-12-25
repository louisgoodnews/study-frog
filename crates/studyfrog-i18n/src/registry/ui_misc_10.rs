//! The `ui-misc` entries of the key registry, part 10 (EPIC-087).

use super::KeyEntry;
use crate::registry::entry;

/// Registry entries of the `ui-misc` area, part 10 (tooltip explanations, rail screens).
pub const ENTRIES: &[KeyEntry] = &[
    entry(
        "ui-tips-explain-rehearse",
        "Study the items that are due for recall now.",
        "ui-misc",
    ),
    entry(
        "ui-tips-explain-match",
        "A memory game: find the matching pairs of cards.",
        "ui-misc",
    ),
    entry(
        "ui-tips-explain-calendar",
        "Sessions, reminders and the timetable, by day, week or month.",
        "ui-misc",
    ),
    entry(
        "ui-tips-explain-homework",
        "Assignments with their due dates and status.",
        "ui-misc",
    ),
    entry(
        "ui-tips-explain-board",
        "A board of your work, in columns by status.",
        "ui-misc",
    ),
    entry(
        "ui-tips-explain-reports",
        "Analytics on your memory and study habits.",
        "ui-misc",
    ),
    entry(
        "ui-tips-explain-diary",
        "A journal of your study, one entry a day.",
        "ui-misc",
    ),
    entry(
        "ui-tips-explain-achievements",
        "Your progress and the milestones you have reached.",
        "ui-misc",
    ),
    entry(
        "ui-tips-explain-graph",
        "How your notes and stacks link together.",
        "ui-misc",
    ),
    entry(
        "ui-tips-explain-canvas",
        "A free board to arrange notes and items.",
        "ui-misc",
    ),
    entry(
        "ui-tips-explain-assistant",
        "Ask the AI assistant about your study material.",
        "ui-misc",
    ),
    entry(
        "ui-tips-explain-prompts",
        "Interactive AI prompt templates.",
        "ui-misc",
    ),
    entry(
        "ui-tips-explain-console",
        "The ScriptStudio and FrogScript workbench.",
        "ui-misc",
    ),
    entry(
        "ui-tips-explain-settings",
        "Preferences and appearance for the app.",
        "ui-misc",
    ),
    entry(
        "ui-tips-explain-help",
        "Documentation and guides for each screen.",
        "ui-misc",
    ),
];
