//! The `home` entries of the key registry (TASK-0333). Generated from `locales/en`.

use super::{KeyEntry, entry};

/// Registry entries of the `home` area: the first-run tour offer on Home.
pub const HOME: &[KeyEntry] = &[
    entry(
        "home-tour-title",
        "New here? Take the first steps",
        "home",
    ),
    entry(
        "home-tour-intro",
        "A short tour: a stack, a card, a rehearsal and the calendar. It stays in Help.",
        "home",
    ),
    entry("home-tour-group", "First steps offer", "home"),
    entry("home-tour-start-button", "Start the tour", "home"),
    entry(
        "home-tour-start-hint",
        "Starts the first-run tour, one step at a time.",
        "home",
    ),
    entry("home-tour-decline-button", "Not now", "home"),
    entry(
        "home-tour-decline-hint",
        "Hides this card. The tour stays in Help.",
        "home",
    ),
];
