//! Lists the trash, deletes the entries that have reached 30 days, and empties the trash on demand.
//! Entries whose manifest cannot be read are left out of the list, and they are removed when emptying.

use std::fs;
use std::path::Path;

use crate::session::ServiceError;
use crate::trash::{TrashEntry, is_expired, trash_root};
use crate::trash_manifest::read_manifest;
use crate::trash_move::io_err;

/// The readable entries in the trash of `root`, newest deletion first.
pub fn list_trash(root: &Path) -> Result<Vec<TrashEntry>, ServiceError> {
    let base = trash_root(root);
    if !base.is_dir() {
        return Ok(Vec::new());
    }
    let read = fs::read_dir(&base).map_err(|e| io_err(&base, &e))?;
    let mut entries = Vec::new();
    for dirent in read.flatten() {
        let name = dirent.file_name().to_string_lossy().into_owned();
        if dirent.path().is_dir()
            && let Ok(entry) = read_manifest(&dirent.path(), &name)
        {
            entries.push(entry);
        }
    }
    entries.sort_by(|a, b| b.deleted_ms.cmp(&a.deleted_ms).then(a.id.cmp(&b.id)));
    Ok(entries)
}

/// Deletes for good the entries of `root`'s trash that have been there 30 days by `now` (milliseconds
/// since the Unix epoch). Returns how many were deleted.
pub fn expire_due(root: &Path, now: u64) -> Result<usize, ServiceError> {
    let mut deleted = 0;
    for entry in list_trash(root)? {
        if is_expired(entry.deleted_ms, now) {
            let dir = trash_root(root).join(&entry.id);
            fs::remove_dir_all(&dir).map_err(|e| io_err(&dir, &e))?;
            deleted += 1;
        }
    }
    Ok(deleted)
}

/// Deletes every entry of `root`'s trash for good. Returns how many entries were there.
pub fn empty_trash(root: &Path) -> Result<usize, ServiceError> {
    let base = trash_root(root);
    if !base.is_dir() {
        return Ok(0);
    }
    let count = fs::read_dir(&base)
        .map_err(|e| io_err(&base, &e))?
        .flatten()
        .filter(|d| d.path().is_dir())
        .count();
    fs::remove_dir_all(&base).map_err(|e| io_err(&base, &e))?;
    Ok(count)
}

/// Deletes one entry of `root`'s trash for good. Refused when no entry has that id.
pub fn delete_entry(root: &Path, id: &str) -> Result<(), ServiceError> {
    let dir = trash_root(root).join(id);
    if id.is_empty() || id.contains('/') || id.contains("..") || !dir.is_dir() {
        return Err(ServiceError::Invalid(format!(
            "\"{id}\" is not in the trash"
        )));
    }
    fs::remove_dir_all(&dir).map_err(|e| io_err(&dir, &e))
}
