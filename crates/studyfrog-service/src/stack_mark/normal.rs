//! Finding the vault's normal folders, the ones that are not stacks, for the mark-as-stack picker.

use std::fs;
use std::path::Path;

use studyfrog_store::stackmap::STACK_FILE;

use crate::session::{ServiceError, VaultSession};

/// List relative directory paths in the vault that are normal folders (not marked with `_stack.md`).
pub fn list_normal_folders(session: &VaultSession) -> Result<Vec<String>, ServiceError> {
    let mut out = Vec::new();
    walk_normal(&session.root, &session.root, &mut out)?;
    out.sort();
    Ok(out)
}

/// Add the normal folders under `dir` to `out`, relative to `root`; hidden folders and `wiki` are skipped.
fn walk_normal(root: &Path, dir: &Path, out: &mut Vec<String>) -> Result<(), ServiceError> {
    let entries = fs::read_dir(dir).map_err(|e| ServiceError::Io(e.to_string()))?;
    for entry in entries {
        let entry = entry.map_err(|e| ServiceError::Io(e.to_string()))?;
        let path = entry.path();
        if path.is_dir() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.starts_with('.') || name == "wiki" {
                continue;
            }
            let rel = path
                .strip_prefix(root)
                .map_err(|e| ServiceError::Io(e.to_string()))?
                .to_string_lossy()
                .into_owned();
            if !path.join(STACK_FILE).is_file() {
                out.push(rel);
            }
            walk_normal(root, &path, out)?;
        }
    }
    Ok(())
}
