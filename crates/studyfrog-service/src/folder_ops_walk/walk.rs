//! Listing the files of a vault folder, as vault-relative paths, for folder operations.

use std::fs;
use std::path::Path;

use crate::session::ServiceError;

/// Recursively list all files relative to `root` under directory `rel_dir`.
pub fn walk_rel_files(root: &Path, rel_dir: &str) -> Result<Vec<String>, ServiceError> {
    let mut files = Vec::new();
    let dir = if rel_dir.is_empty() {
        root.to_path_buf()
    } else {
        root.join(rel_dir)
    };
    walk_dir_inner(root, &dir, &mut files)?;
    files.sort();
    Ok(files)
}

/// Add the files under `dir` to `files`, as paths relative to `root`; hidden folders and `.studyfrog/` are skipped.
fn walk_dir_inner(root: &Path, dir: &Path, files: &mut Vec<String>) -> Result<(), ServiceError> {
    if !dir.is_dir() {
        return Ok(());
    }
    let entries = fs::read_dir(dir).map_err(|e| ServiceError::Io(e.to_string()))?;
    for entry in entries {
        let entry = entry.map_err(|e| ServiceError::Io(e.to_string()))?;
        let p = entry.path();
        if p.is_dir() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if !name.starts_with('.') {
                walk_dir_inner(root, &p, files)?;
            }
        } else if p.is_file() {
            let rel = p
                .strip_prefix(root)
                .map_err(|e| ServiceError::Io(e.to_string()))?
                .to_string_lossy()
                .replace(std::path::MAIN_SEPARATOR, "/");
            if !rel.starts_with(".studyfrog/") {
                files.push(rel);
            }
        }
    }
    Ok(())
}
