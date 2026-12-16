//! Listing the folders and files of the vault, for the folder browser.
use std::fs;
use std::path::Path;

use crate::folders_types::{EntryKind, FolderEntry};

/// List every folder and file of the vault below its root, leaving out hidden entries.
pub(super) fn scan_vault(root: &Path) -> Result<Vec<FolderEntry>, String> {
    let mut entries = Vec::new();
    scan_dir(root, root, "", 0, &mut entries)?;
    Ok(entries)
}

/// List the entries of one folder into `out`, recursing into its subfolders.
fn scan_dir(
    _root: &Path,
    dir: &Path,
    rel_parent: &str,
    depth: usize,
    out: &mut Vec<FolderEntry>,
) -> Result<(), String> {
    let read = match fs::read_dir(dir) {
        Ok(r) => r,
        Err(_) => return Ok(()),
    };
    for entry in read.filter_map(Result::ok) {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') || name == ".studyfrog" {
            continue;
        }
        let rel = if rel_parent.is_empty() {
            name.clone()
        } else {
            format!("{rel_parent}/{name}")
        };
        let meta = entry.metadata().ok();
        let mtime_ns = meta
            .as_ref()
            .and_then(|m| m.modified().ok())
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map_or(0, |d| d.as_nanos() as i64);
        let size_bytes = meta.as_ref().map_or(0, std::fs::Metadata::len);

        if path.is_dir() {
            let is_stack = path.join("_stack.md").is_file();
            out.push(FolderEntry {
                rel_path: rel.clone(),
                name: name.clone(),
                is_folder: true,
                is_stack,
                parent: rel_parent.to_owned(),
                depth,
                kind: EntryKind::Folder,
                mtime_ns,
                size_bytes: 0,
            });
            scan_dir(_root, &path, &rel, depth + 1, out)?;
        } else if path.is_file() {
            if name == "_stack.md" {
                continue;
            }
            let kind = if name.ends_with(".md") {
                EntryKind::Markdown
            } else if name.ends_with(".pdf") {
                EntryKind::Pdf
            } else if name.ends_with(".png")
                || name.ends_with(".jpg")
                || name.ends_with(".jpeg")
                || name.ends_with(".gif")
                || name.ends_with(".webp")
            {
                EntryKind::Image
            } else {
                let ext = name
                    .rsplit_once('.')
                    .map_or("DOC", |(_, e)| e)
                    .to_ascii_uppercase();
                EntryKind::Other(ext)
            };
            out.push(FolderEntry {
                rel_path: rel,
                name,
                is_folder: false,
                is_stack: false,
                parent: rel_parent.to_owned(),
                depth,
                kind,
                mtime_ns,
                size_bytes,
            });
        }
    }
    Ok(())
}
