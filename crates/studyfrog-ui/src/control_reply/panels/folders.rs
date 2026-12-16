//! The answers of the folders screen: the folder list and the folder opened. Pure.

use serde_json::{Value, json};

use crate::state::State;

/// Folder entries a `folders` answer lists at most.
const MAX_FOLDERS: usize = 500;

/// The folders answer: the entry count, whether the list was cut short, and the first entries.
pub(super) fn folders_json(state: &State) -> Value {
    let entries: Vec<Value> = state
        .folders
        .entries
        .iter()
        .take(MAX_FOLDERS)
        .map(|e| folder_json(state, e))
        .collect();
    json!({
        "count": state.folders.entries.len(),
        "truncated": state.folders.entries.len() > MAX_FOLDERS,
        "entries": entries,
    })
}

/// The JSON of one folder entry, with its expanded and selected flags.
fn folder_json(state: &State, e: &crate::folders_types::FolderEntry) -> Value {
    json!({
        "path": e.rel_path, "name": e.name, "folder": e.is_folder, "stack": e.is_stack,
        "depth": e.depth, "expanded": state.folders.expanded.contains(&e.rel_path),
        "selected": state.folders.selected.as_deref() == Some(e.rel_path.as_str()),
    })
}

/// The folder opened: its own entry and the names of its children.
pub(super) fn folder_opened(state: &State, path: &str) -> Result<Value, String> {
    let path = path.trim_matches('/');
    let entry = state
        .folders
        .entries
        .iter()
        .find(|e| e.rel_path == path)
        .ok_or_else(|| format!("no file or folder {path} in the vault"))?;
    let children: Vec<&str> = state
        .folders
        .entries
        .iter()
        .filter(|e| e.parent == path)
        .map(|e| e.name.as_str())
        .collect();
    let mut answer = folder_json(state, entry);
    if let Some(o) = answer.as_object_mut() {
        o.insert("children".into(), json!(children));
    }
    Ok(answer)
}
