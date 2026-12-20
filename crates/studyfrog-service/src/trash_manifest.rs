//! Reads and writes the manifest of a trash entry: the deletion time and the original path of each part.
//! The format is one `key=value` line per field, with `part=dir|file<TAB>path` for each part.

use std::fs;
use std::path::Path;

use crate::session::ServiceError;
use crate::trash::{MANIFEST, TrashEntry, TrashPart};

/// Wraps an I/O error about one path as a service error.
fn io_err(path: &Path, err: &std::io::Error) -> ServiceError {
    ServiceError::Io(format!("{}: {err}", path.display()))
}

/// Writes the manifest of `entry` into its folder `dir`.
pub fn write_manifest(dir: &Path, entry: &TrashEntry) -> Result<(), ServiceError> {
    let mut text = format!("deleted_ms={}\n", entry.deleted_ms);
    for part in &entry.parts {
        let kind = if part.is_folder { "dir" } else { "file" };
        text.push_str(&format!("part={kind}\t{}\n", part.original));
    }
    let path = dir.join(MANIFEST);
    fs::write(&path, text).map_err(|e| io_err(&path, &e))
}

/// Reads the manifest in `dir`, giving the entry named `id`. Unreadable manifests are an error.
pub fn read_manifest(dir: &Path, id: &str) -> Result<TrashEntry, ServiceError> {
    let path = dir.join(MANIFEST);
    let text = fs::read_to_string(&path).map_err(|e| io_err(&path, &e))?;
    let mut deleted_ms = None;
    let mut parts = Vec::new();
    for line in text.lines() {
        match line.split_once('=') {
            Some(("deleted_ms", v)) => deleted_ms = v.parse::<u64>().ok(),
            Some(("part", v)) => parts.push(parse_part(v)?),
            _ => {}
        }
    }
    let deleted_ms =
        deleted_ms.ok_or_else(|| ServiceError::Io(format!("{id}: no deletion time")))?;
    Ok(TrashEntry {
        id: id.to_owned(),
        deleted_ms,
        parts,
    })
}

/// Parses one `dir|file<TAB>path` value of a part line.
fn parse_part(value: &str) -> Result<TrashPart, ServiceError> {
    let (kind, original) = value
        .split_once('\t')
        .ok_or_else(|| ServiceError::Io(format!("bad trash part: {value}")))?;
    let is_folder = match kind {
        "dir" => true,
        "file" => false,
        _ => return Err(ServiceError::Io(format!("bad trash part kind: {kind}"))),
    };
    Ok(TrashPart {
        original: original.to_owned(),
        is_folder,
    })
}
