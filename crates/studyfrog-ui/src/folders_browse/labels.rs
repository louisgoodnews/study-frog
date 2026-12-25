//! Facts shown for an entry in the Folders view: its child count, display name and kind label.
use crate::folders_types::{EntryKind, FolderEntry};
use crate::view::help::tr;

/// Direct child count for a folder path.
pub fn child_count(entries: &[FolderEntry], folder_path: &str) -> usize {
    entries.iter().filter(|e| e.parent == folder_path).count()
}

/// Display name of an entry (`.md` stripped for markdown notes).
pub fn display_name(entry: &FolderEntry) -> String {
    if entry.kind == EntryKind::Markdown {
        entry
            .name
            .strip_suffix(".md")
            .unwrap_or(&entry.name)
            .to_owned()
    } else {
        entry.name.clone()
    }
}

/// Human-readable kind label for the Detailed List view.
pub fn kind_label(entry: &FolderEntry) -> String {
    if entry.is_folder {
        return tr(if entry.is_stack {
            "ui-modals-kind-stack"
        } else {
            "folders-kind-folder"
        });
    }
    match &entry.kind {
        EntryKind::Folder => tr("folders-kind-folder"),
        EntryKind::Markdown => tr("graph-canvas-rule-markdown"),
        EntryKind::Pdf => tr("shell-burger-pdf-title"),
        EntryKind::Image => tr("folders-kind-image"),
        EntryKind::Other(ext) => ext.clone(),
    }
}
