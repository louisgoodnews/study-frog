//! The `welcome` entries of the key registry: the page shown before a vault is open.

use super::{KeyEntry, entry};

/// Registry entries of the welcome page, which lives in the `shell` file.
pub const WELCOME: &[KeyEntry] = &[
    entry("welcome-title", "Welcome to StudyFrog", "welcome"),
    entry(
        "welcome-intro",
        "Write notes in Markdown, turn them into flashcards, and rehearse them with spaced repetition. Everything stays in a folder on this computer.",
        "welcome",
    ),
    entry(
        "welcome-opening",
        "Opening and indexing the vault…",
        "welcome",
    ),
    entry("welcome-open", "Open or create a vault…", "welcome"),
    entry(
        "welcome-open-hint",
        "Opens a vault, or creates one in a new folder.",
        "welcome",
    ),
    entry("welcome-restore", "Restore from a backup…", "welcome"),
    entry(
        "welcome-restore-hint",
        "Restores the vault from a backup file you choose.",
        "welcome",
    ),
    entry("welcome-recent", "Recent vaults", "welcome"),
    entry("welcome-recent-hint", "Opens this recent vault.", "welcome"),
];
