//! Lookups by file name: which adapter reads a name, and how a chosen path is described.

use std::path::Path;

use super::adapter::Adapter;
use super::table::ADAPTERS;

/// The adapter for a file name.
pub fn adapter_for(name: &str) -> Option<&'static Adapter> {
    let ext = name.rsplit_once('.')?.1.to_lowercase();
    ADAPTERS
        .iter()
        .find(|a| a.extensions.contains(&ext.as_str()))
}

/// Whether the file is read as CSV or TSV (by its extension).
pub fn is_csv_path(path: &Path) -> bool {
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned());
    name.and_then(|n| adapter_for(&n))
        .is_some_and(|a| a.name.starts_with("CSV"))
}

/// What the import dialog says about a chosen path before anything is read: which importer it looks
/// like, or that none reads it yet (PDF documents, for one). Pure: the caller says whether it is a
/// folder.
pub fn describe_input(path: &str, is_dir: bool) -> String {
    let path = path.trim();
    if path.is_empty() {
        return String::new();
    }
    if is_dir {
        return "Looks like an Obsidian vault folder.".to_owned();
    }
    let name = path.rsplit(['/', '\\']).next().unwrap_or(path);
    match adapter_for(name) {
        Some(a) => format!("Looks like {}.", a.name),
        None => {
            let known: Vec<&str> = ADAPTERS
                .iter()
                .flat_map(|a| a.extensions.iter().copied())
                .collect();
            format!(
                "{name} is not a file an importer reads yet. Supported: {}, or an Obsidian vault folder.",
                known.join(", ")
            )
        }
    }
}
