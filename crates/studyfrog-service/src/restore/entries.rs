//! Names of the archive entries and of the folders a backup restores into.

/// Archive prefix of the vault's own files.
pub(super) const VAULT_PREFIX: &str = "vault/";
/// Archive name of the search index database.
pub(super) const DATABASE_ENTRY: &str = "database/index.sqlite";
/// Archive name of the app settings.
pub(super) const SETTINGS_ENTRY: &str = "config/app.toml";
/// Archive name of the API keys.
pub(super) const KEYS_ENTRY: &str = "config/secrets.toml";
/// Archive name of the model provider settings.
pub(super) const PROVIDERS_ENTRY: &str = "config/providers.toml";
/// Folder inside the vault that holds the index database.
pub(super) const INDEX_DIR: &str = ".studyfrog";
