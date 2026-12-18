//! The agent's connections and conversations: which models the user connected, where their keys are,
//! and one question to one model. Nothing here sends text unless the provider may receive it.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::Write;
use std::path::Path;

use studyfrog_agent::provider::{Message, Provider, Transport, host_of, may_send};
use studyfrog_agent::settings::{
    PROVIDERS_FILE, SECRETS_FILE, parse_providers, parse_secrets, provider_problem,
    render_providers, render_secrets,
};
use studyfrog_agent::wire::{build_request, parse_reply};

use crate::backup::set_private;
use crate::session::ServiceError;

/// The connections of the profile in use.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Connections {
    /// The models the user connected.
    pub providers: Vec<Provider>,
    /// Names of the connections that have an API key (the keys themselves are never passed around).
    pub with_key: BTreeSet<String>,
    /// Why a file was not used, if so.
    pub error: Option<String>,
}

/// Turns an I/O error on a path into a service error that names the path.
fn io_err(path: &Path, e: &std::io::Error) -> ServiceError {
    ServiceError::Io(format!("{}: {e}", path.display()))
}

/// The API keys saved in a folder's secrets file, or an empty map when there is none.
fn keys_of(dir: &Path) -> Result<BTreeMap<String, String>, String> {
    match fs::read_to_string(dir.join(SECRETS_FILE)) {
        Ok(text) => parse_secrets(&text).map_err(|e| format!("{SECRETS_FILE} is not used: {e}")),
        Err(_) => Ok(BTreeMap::new()),
    }
}

/// Read the connections from the config folder `dir`.
pub fn load_connections(dir: &Path) -> Connections {
    let mut out = Connections::default();
    if let Ok(text) = fs::read_to_string(dir.join(PROVIDERS_FILE)) {
        match parse_providers(&text) {
            Ok(p) => out.providers = p,
            Err(e) => out.error = Some(format!("{PROVIDERS_FILE} is not used: {e}")),
        }
    }
    match keys_of(dir) {
        Ok(keys) => out.with_key = keys.into_keys().collect(),
        Err(e) => out.error = out.error.or(Some(e)),
    }
    out
}

/// Writes a file through a temporary file so it is never half written, owner-only when private.
fn write_file(dir: &Path, file: &str, text: &str, private: bool) -> Result<(), ServiceError> {
    fs::create_dir_all(dir).map_err(|e| io_err(dir, &e))?;
    let (target, temp) = (dir.join(file), dir.join(format!("{file}.tmp")));
    fs::write(&temp, text).map_err(|e| io_err(&temp, &e))?;
    if private {
        set_private(&temp)?;
    }
    fs::rename(&temp, &target).map_err(|e| io_err(&target, &e))
}

/// Store the list of connections (checked first).
pub fn save_providers(dir: &Path, list: &[Provider]) -> Result<(), ServiceError> {
    for (i, p) in list.iter().enumerate() {
        if let Some(why) = provider_problem(p, &list[..i]) {
            return Err(ServiceError::Invalid(why));
        }
    }
    write_file(dir, PROVIDERS_FILE, &render_providers(list), false)
}

/// Set (or with `None` remove) the API key of a connection. The file is readable by the owner only.
pub fn set_key(dir: &Path, name: &str, key: Option<&str>) -> Result<(), ServiceError> {
    let mut keys = keys_of(dir).map_err(ServiceError::Invalid)?;
    match key.map(str::trim).filter(|k| !k.is_empty()) {
        Some(k) if k.chars().any(char::is_control) => {
            return Err(ServiceError::Invalid("a key is one line".to_owned()));
        }
        Some(k) => keys.insert(name.to_owned(), k.to_owned()),
        None => keys.remove(name),
    };
    write_file(dir, SECRETS_FILE, &render_secrets(&keys), true)
}

mod calls;
pub use calls::*;
