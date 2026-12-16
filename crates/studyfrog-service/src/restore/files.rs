//! File-system helpers for a restore: errors that name their path, safe names and extraction.

use std::fs::{self, File};
use std::path::{Component, Path, PathBuf};

use crate::session::ServiceError;
use crate::tar::{TarEntry, tar_copy};

/// Wraps an I/O error with the path it happened on.
pub(super) fn io_err(path: &Path, e: std::io::Error) -> ServiceError {
    ServiceError::Io(format!("{}: {e}", path.display()))
}

/// A path inside the archive as a safe relative path: no `..`, no root, no empty parts.
pub(super) fn safe_relative(name: &str) -> Option<PathBuf> {
    let path = Path::new(name);
    let plain = path.components().all(|c| matches!(c, Component::Normal(_)));
    (plain && !name.is_empty() && !name.contains('\\')).then(|| path.to_owned())
}

/// Creates a new file at `to` and copies the entry into it; an existing file is an error.
pub(super) fn extract(
    r: &mut impl std::io::Read,
    entry: &TarEntry,
    to: &Path,
) -> Result<(), ServiceError> {
    if let Some(dir) = to.parent() {
        fs::create_dir_all(dir).map_err(|e| io_err(dir, e))?;
    }
    let mut f = File::create_new(to).map_err(|e| io_err(to, e))?;
    tar_copy(r, entry, &mut f).map_err(|e| io_err(to, e))
}
