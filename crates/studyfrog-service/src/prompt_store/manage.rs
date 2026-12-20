//! Renaming and deleting saved prompts. A rename writes the new file before the old one is removed.

use std::fs;
use std::path::{Path, PathBuf};

use super::checks::{io_error, target};
use super::{open_prompt, save_prompt};
use crate::session::ServiceError;

/// Delete the saved prompt `name` from `dir`. Refused for a built-in prompt name.
pub fn delete_prompt(dir: &Path, name: &str) -> Result<(), ServiceError> {
    let path = target(dir, name)?;
    fs::remove_file(&path).map_err(|e| io_error(&path, e))
}

/// Rename the saved prompt `old` to `new` in `dir`. Refused when `new` is taken, or is a built-in prompt name.
pub fn rename_prompt(dir: &Path, old: &str, new: &str) -> Result<PathBuf, ServiceError> {
    let new_path = target(dir, new)?;
    if new_path.exists() {
        return Err(ServiceError::Conflict(format!(
            "a saved prompt named `{new}` already exists"
        )));
    }
    let mut graph = open_prompt(dir, old)?;
    graph.name = new.to_owned();
    let path = save_prompt(dir, &graph)?;
    delete_prompt(dir, old)?;
    Ok(path)
}
