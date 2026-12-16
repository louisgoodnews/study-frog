//! The scripts file as it is read, before any check: the file's keys and each raw `[[job]]` entry.

use serde::Deserialize;

/// The file's top-level keys; each job stays raw until it is checked.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct RawFile {
    pub(super) python: Option<String>,
    #[serde(default)]
    pub(super) job: Vec<toml::Value>,
}

/// One `[[job]]` entry as written, with every field optional where the file may omit it.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct RawJob {
    pub(super) name: String,
    pub(super) script: String,
    #[serde(default)]
    pub(super) args: Vec<String>,
    pub(super) schedule: Option<String>,
    #[serde(default)]
    pub(super) on: Vec<String>,
    pub(super) timeout: Option<u64>,
    pub(super) access: Option<String>,
    #[serde(default)]
    pub(super) allow_destructive: bool,
    pub(super) enabled: Option<bool>,
}
