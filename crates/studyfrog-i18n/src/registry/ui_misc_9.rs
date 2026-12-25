//! The `ui-misc` entries of the key registry, part 9 (EPIC-087).

use super::KeyEntry;
use crate::registry::entry;

/// Registry entries of the `ui-misc` area, part 9 (tooltip explanations, chrome and study screens).
pub const ENTRIES: &[KeyEntry] = &[
    entry(
        "ui-tips-explain-sidebar",
        "Opens or closes the list of screens on the left.",
        "ui-misc",
    ),
    entry(
        "ui-tips-explain-vault",
        "Opens the list of vaults, to switch to another one.",
        "ui-misc",
    ),
    entry(
        "ui-tips-explain-help-screen",
        "Shows the help page for the screen you are on.",
        "ui-misc",
    ),
    entry(
        "ui-tips-explain-profile",
        "Your profile, and the vault that is open.",
        "ui-misc",
    ),
    entry(
        "ui-tips-explain-app-settings",
        "Settings for the app and for the open vault.",
        "ui-misc",
    ),
    entry(
        "ui-tips-explain-notifications",
        "Reminders and messages from the app.",
        "ui-misc",
    ),
    entry(
        "ui-tips-explain-back",
        "Goes back to the screen you were on before.",
        "ui-misc",
    ),
    entry(
        "ui-tips-explain-forward",
        "Goes forward again after going back.",
        "ui-misc",
    ),
    entry(
        "ui-tips-explain-timer",
        "Shows the timer for focused study.",
        "ui-misc",
    ),
    entry(
        "ui-tips-explain-history",
        "The screens you have visited, to go back to one of them.",
        "ui-misc",
    ),
    entry(
        "ui-tips-explain-zen",
        "Hides everything except the work in front of you.",
        "ui-misc",
    ),
    entry("ui-tips-explain-close", "Closes this dialog.", "ui-misc"),
    entry("ui-tips-explain-dismiss", "Hides this message.", "ui-misc"),
    entry(
        "ui-tips-explain-home",
        "Your overview: what is due today and where to start.",
        "ui-misc",
    ),
    entry(
        "ui-tips-explain-folders",
        "The vault's stacks and items, as folders.",
        "ui-misc",
    ),
    entry(
        "ui-tips-explain-items",
        "All cards, notes and questions, as a list.",
        "ui-misc",
    ),
];
