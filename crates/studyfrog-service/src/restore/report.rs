//! What a restore did: the vault it made and what it put back.

use std::path::PathBuf;

/// What a restore did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RestoreReport {
    /// The new vault folder.
    pub vault: PathBuf,
    /// Files restored (without the database and the settings).
    pub files: u32,
    /// The app settings were restored (the previous ones are kept as `app.toml.before-restore`).
    pub settings_restored: bool,
    /// The API keys were restored.
    pub keys_restored: bool,
}
