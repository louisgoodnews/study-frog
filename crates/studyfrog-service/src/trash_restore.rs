//! Restores a trash entry to the places its parts had before the deletion. Nothing is overwritten: if a
//! part's original path exists again, the restore is refused and the entry stays in the trash.

use std::fs;

use crate::session::{ServiceError, VaultSession};
use crate::trash::{TrashEntry, refresh_index, trash_root};
use crate::trash_manifest::read_manifest;
use crate::trash_move::{io_err, return_parts};

/// Restores the trash entry `id`, with its items, content and history (the history is keyed by the
/// item identity inside the file, so it is untouched). Returns the restored entry.
pub fn restore_entry(session: &mut VaultSession, id: &str) -> Result<TrashEntry, ServiceError> {
    if id.is_empty() || id.contains('/') || id.contains('\\') || id.contains("..") {
        return Err(ServiceError::Invalid(format!(
            "\"{id}\" is not a trash entry"
        )));
    }
    let base = trash_root(&session.root);
    let dir = base.join(id);
    if !dir.is_dir() {
        return Err(ServiceError::Invalid(format!(
            "\"{id}\" is not in the trash"
        )));
    }
    let entry = read_manifest(&dir, id)?;
    for part in &entry.parts {
        if session.root.join(&part.original).exists() {
            return Err(ServiceError::Conflict(format!(
                "\"{}\" already exists, so it cannot be restored",
                part.original
            )));
        }
    }
    return_parts(&session.root, &dir, &entry.parts)?;
    fs::remove_dir_all(&dir).map_err(|e| io_err(&dir, &e))?;
    refresh_index(session)?;
    Ok(entry)
}
