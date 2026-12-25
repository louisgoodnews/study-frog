//! Part 05 of the `ui-games` entries of the key registry (EPIC-087).

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-games` area (part 05).
pub const ENTRIES: &[KeyEntry] = &[
    entry("games-bio-timeline-heading", "Recent bio timeline", "games"),
    entry("games-bio-empty", "No bio events logged yet.", "games"),
    entry("games-bio-delete", "Delete", "games"),
    entry("games-bio-delete-hint", "Deletes this bio event.", "games"),
    entry("games-bio-checkin-heading", "Quick bio check-in", "games"),
    entry("games-bio-skip", "Skip", "games"),
    entry(
        "games-bio-skip-hint",
        "Dismisses this bio check-in for the current session.",
        "games",
    ),
    entry(
        "games-bio-checkin-note",
        "Optional: log when you last ate, drank, or slept so Reports can track patterns.",
        "games",
    ),
    entry("games-bio-drank", "Drank", "games"),
    entry("games-bio-ate", "Ate", "games"),
    entry("games-bio-slept", "Slept 7h", "games"),
    entry("games-bio-ago-now", "Just now", "games"),
    entry("games-bio-ago-30m", "30m ago", "games"),
    entry("games-bio-ago-1h", "1h ago", "games"),
    entry("games-bio-ago-2h", "2h+ ago", "games"),
    entry(
        "games-bio-quick-hint",
        "Logs { $prefix } ({ $chip }).",
        "games",
    ),
    entry(
        "games-companion-unlocked",
        "Achievement unlocked: { $title }",
        "games",
    ),
    entry(
        "games-companion-reward",
        "Unlocked companion reward: { $name }",
        "games",
    ),
    entry("games-companion-equip", "Equip", "games"),
    entry(
        "games-companion-equip-hint",
        "Equips this companion reward right away.",
        "games",
    ),
    entry("games-companion-dismiss", "Dismiss", "games"),
    entry(
        "games-companion-dismiss-hint",
        "Closes this reveal and shows the next unlocked achievement, if any.",
        "games",
    ),
    entry("games-companion-show", "Show companion frog", "games"),
    entry(
        "games-companion-show-hint",
        "Shows or hides your non-punitive StudyFrog companion.",
        "games",
    ),
    entry(
        "games-companion-heading",
        "StudyFrog Companion ({ $mood })",
        "games",
    ),
    entry("games-companion-equipped", "{ $name } (Equipped)", "games"),
    entry("games-companion-locked", "{ $name } (Locked)", "games"),
    entry("games-companion-equip-item", "Equip { $name }", "games"),
];
