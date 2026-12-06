//! Unpacks a runtime `.tar.bz2` archive into a folder, dropping the archive's one top folder (DEC-0041). Entries that
//! would leave the folder, and links, are refused, so an archive cannot write outside its destination.

use std::fs::{self, File};
use std::path::{Component, Path, PathBuf};

use bzip2::read::BzDecoder;

/// Unpacks `archive` into `dest`, removing the first path component of every entry (the archive's top folder).
/// The top folder itself is not written. Returns a sentence for the user on failure.
pub fn unpack_archive(archive: &Path, dest: &Path) -> Result<(), String> {
    let file =
        File::open(archive).map_err(|e| format!("cannot open {}: {e}", archive.display()))?;
    fs::create_dir_all(dest).map_err(|e| format!("cannot create {}: {e}", dest.display()))?;
    let mut tar = tar::Archive::new(BzDecoder::new(file));
    let entries = tar
        .entries()
        .map_err(|e| format!("the archive is damaged: {e}"))?;
    for entry in entries {
        let mut entry = entry.map_err(|e| format!("the archive is damaged: {e}"))?;
        let kind = entry.header().entry_type();
        if kind.is_symlink() || kind.is_hard_link() {
            return Err("the archive contains a link, which is refused".to_string());
        }
        let path = entry
            .path()
            .map_err(|e| format!("the archive is damaged: {e}"))?
            .into_owned();
        let Some(rel) = stripped(&path)? else {
            continue;
        };
        let target = dest.join(rel);
        if kind.is_dir() {
            fs::create_dir_all(&target).map_err(|e| format!("{}: {e}", target.display()))?;
            continue;
        }
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
        }
        entry
            .unpack(&target)
            .map_err(|e| format!("{}: {e}", target.display()))?;
    }
    Ok(())
}

/// The entry's path without its top folder. `None` for the top folder itself. An error for a path that is absolute,
/// has a prefix, or climbs with `..`.
fn stripped(path: &Path) -> Result<Option<PathBuf>, String> {
    let unsafe_path = || format!("the archive has an unsafe path: {}", path.display());
    let mut parts = path
        .components()
        .filter(|c| !matches!(c, Component::CurDir));
    match parts.next() {
        None => return Ok(None),
        Some(Component::Normal(_)) => {}
        Some(_) => return Err(unsafe_path()),
    }
    let mut rest = PathBuf::new();
    for part in parts {
        let Component::Normal(name) = part else {
            return Err(unsafe_path());
        };
        rest.push(name);
    }
    Ok((!rest.as_os_str().is_empty()).then_some(rest))
}
