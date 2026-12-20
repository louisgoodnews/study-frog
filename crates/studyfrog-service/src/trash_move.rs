//! Moves a file or folder into the vault trash, with the related items of a question (DEC-0088), and
//! the shared move helpers that the restore also uses.

use std::fs;
use std::path::{Path, PathBuf};

use crate::folder_ops::{check_not_root_or_essential, sanitize_rel_path};
use crate::session::{ServiceError, VaultSession};
use crate::trash::{TrashEntry, TrashPart, now_ms, refresh_index, trash_root};
use crate::trash_manifest::write_manifest;
use crate::trash_related::related_paths;

/// Wraps an I/O error about one path as a service error.
pub fn io_err(path: &Path, err: &std::io::Error) -> ServiceError {
    ServiceError::Io(format!("{}: {err}", path.display()))
}

/// The name of the payload of part `index` inside its entry folder.
pub fn payload_name(index: usize) -> String {
    format!("p{index}")
}

/// Moves `target` (a file or folder, with the related items of a question) into the trash. The
/// entry is returned; the index is refreshed so the items leave their stack and queues.
pub fn trash_path(session: &mut VaultSession, target: &str) -> Result<TrashEntry, ServiceError> {
    let entry = trash_unindexed(session, target)?;
    refresh_index(session)?;
    Ok(entry)
}

/// Moves `target` into the trash as [`trash_path`] does, but leaves the index to the caller, so a bulk
/// delete re-reads the index once instead of once per item.
pub fn trash_unindexed(session: &VaultSession, target: &str) -> Result<TrashEntry, ServiceError> {
    let parts = plan_parts(session, target)?;
    let base = trash_root(&session.root);
    fs::create_dir_all(&base).map_err(|e| io_err(&base, &e))?;
    let entry = new_entry(&base, now_ms(), parts)?;
    let dir = base.join(&entry.id);
    let moved = write_manifest(&dir, &entry).and_then(|()| move_parts(&session.root, &dir, &entry));
    if let Err(e) = moved {
        let _ = fs::remove_dir_all(&dir);
        return Err(e);
    }
    Ok(entry)
}

/// The parts a delete of `target` removes: the target, and for a question its related items.
fn plan_parts(session: &VaultSession, target: &str) -> Result<Vec<TrashPart>, ServiceError> {
    let clean = sanitize_rel_path(target)?;
    check_not_root_or_essential(&clean)?;
    if clean.split('/').next().is_some_and(|s| s.starts_with('.')) {
        return Err(ServiceError::Invalid(
            "hidden items cannot be moved to the trash".into(),
        ));
    }
    let full = session.root.join(&clean);
    if !full.exists() {
        return Err(ServiceError::Invalid(format!("\"{clean}\" does not exist")));
    }
    if full.is_dir() {
        return Ok(vec![TrashPart {
            original: clean,
            is_folder: true,
        }]);
    }
    let mut parts = vec![TrashPart {
        original: clean.clone(),
        is_folder: false,
    }];
    for rel in related_paths(&session.conn, &clean)? {
        parts.push(TrashPart {
            original: rel,
            is_folder: false,
        });
    }
    Ok(parts)
}

/// Creates the folder of a new entry under `base`, with a name no other entry has.
fn new_entry(
    base: &Path,
    deleted_ms: u64,
    parts: Vec<TrashPart>,
) -> Result<TrashEntry, ServiceError> {
    for seq in 0..1000 {
        let id = format!("{deleted_ms}-{seq}");
        match fs::create_dir(base.join(&id)) {
            Ok(()) => {
                return Ok(TrashEntry {
                    id,
                    deleted_ms,
                    parts,
                });
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(io_err(&base.join(&id), &e)),
        }
    }
    Err(ServiceError::Io("no free trash entry name".into()))
}

/// Moves each part of `entry` into `dir`. A failure moves the parts already moved back.
fn move_parts(root: &Path, dir: &Path, entry: &TrashEntry) -> Result<(), ServiceError> {
    for (i, part) in entry.parts.iter().enumerate() {
        let from = root.join(&part.original);
        let to = dir.join(payload_name(i));
        if let Err(e) = fs::rename(&from, &to) {
            let _ = return_parts(root, dir, &entry.parts[..i]);
            return Err(io_err(&from, &e));
        }
    }
    Ok(())
}

/// Moves the payloads of `parts` (in the entry folder `dir`) back to their original paths.
pub fn return_parts(root: &Path, dir: &Path, parts: &[TrashPart]) -> Result<(), ServiceError> {
    for (i, part) in parts.iter().enumerate() {
        let to: PathBuf = root.join(&part.original);
        if let Some(parent) = to.parent() {
            fs::create_dir_all(parent).map_err(|e| io_err(parent, &e))?;
        }
        fs::rename(dir.join(payload_name(i)), &to).map_err(|e| io_err(&to, &e))?;
    }
    Ok(())
}
