//! Part 12 of the `ui-modals` entries of the key registry (EPIC-087).

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-modals` area (part 12).
pub(super) const ENTRIES: &[KeyEntry] = &[
    entry(
        "ui-modals-vault-folder-hint",
        "/path/to/your/vault",
        "ui-modals",
    ),
    entry(
        "ui-modals-vault-intro",
        "A vault is a folder of Markdown files that StudyFrog reads and writes. Choose an existing folder, or an empty one to start a new vault.",
        "ui-modals",
    ),
    entry("ui-modals-vault-open", "Open vault", "ui-modals"),
    entry(
        "ui-modals-vault-open-hint",
        "Opens the vault in the folder you typed.",
        "ui-modals",
    ),
    entry(
        "ui-modals-vault-opening",
        "Opening and indexing…",
        "ui-modals",
    ),
    entry("ui-modals-vault-recent", "Recent vaults", "ui-modals"),
    entry(
        "ui-modals-vault-recent-hint",
        "Opens this recent vault.",
        "ui-modals",
    ),
    entry(
        "ui-modals-vault-title",
        "Open or create a vault",
        "ui-modals",
    ),
    entry("ui-modals-verdict-error", "error", "ui-modals"),
    entry(
        "ui-modals-verdict-error-detail",
        "error: { $error }",
        "ui-modals",
    ),
    entry("ui-modals-verdict-exists", "exists", "ui-modals"),
    entry(
        "ui-modals-verdict-exists-at",
        "exists at { $path }",
        "ui-modals",
    ),
    entry("ui-modals-verdict-new", "new", "ui-modals"),
    entry("ui-modals-yes", "yes", "ui-modals"),
];
