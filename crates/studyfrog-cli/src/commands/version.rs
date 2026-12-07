//! The `version` command, and the state snapshot of the command-line crate.

use std::collections::BTreeMap;

use serde_json::json;

use crate::format::{Outcome, outcome};

/// The name of this crate, from its manifest.
pub const NAME: &str = env!("CARGO_PKG_NAME");

/// The version of this crate, from its manifest.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Runs `version`.
#[must_use]
pub fn version() -> Outcome {
    outcome(
        format!("{NAME} {VERSION}"),
        json!({ "name": NAME, "version": VERSION }),
    )
}

/// Reads the command-line crate's state for `debug dump`.
#[must_use]
pub fn snapshot() -> BTreeMap<String, String> {
    BTreeMap::from([("version".to_string(), VERSION.to_string())])
}

#[cfg(test)]
mod tests;
