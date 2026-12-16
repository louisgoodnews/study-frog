//! The export destination: its default file name, and resolving the path the user typed.

use std::path::PathBuf;

use studyfrog_service::pdf_export::ExportTarget;

/// A file-name part of the text's letters and digits, other characters as underscores; `export` when nothing is left.
fn clean_segment(text: &str) -> String {
    let s: String = text
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { '_' })
        .collect();
    if s.trim_matches('_').is_empty() {
        "export".to_string()
    } else {
        s.trim_matches('_').to_string()
    }
}

/// Compute a friendly default file destination for an export target.
pub fn default_destination(state: &crate::state::State, target: &ExportTarget) -> String {
    let filename = match target {
        ExportTarget::SingleItem(uid) => {
            let title = state
                .library
                .items
                .iter()
                .find(|i| i.uid == *uid)
                .map(|i| i.row.title.as_str())
                .unwrap_or("item");
            format!("{}.pdf", clean_segment(title))
        }
        ExportTarget::Stack(folder) => {
            if folder.trim().is_empty() {
                "library.pdf".to_string()
            } else {
                let seg = folder.rsplit('/').next().unwrap_or(folder);
                format!("{}.pdf", clean_segment(seg))
            }
        }
        ExportTarget::Selection(uids) => {
            format!("selection_{}_items.pdf", uids.len())
        }
    };

    if let Some(vault) = &state.vault {
        std::path::Path::new(&vault.root)
            .join(filename)
            .display()
            .to_string()
    } else {
        filename
    }
}

/// Resolve a destination path, appending extension and joining relative paths to vault root.
pub fn resolve_destination_path(vault: Option<&crate::state::VaultInfo>, raw: &str) -> PathBuf {
    let path = PathBuf::from(raw.trim());
    let path_with_ext = if path.extension().is_none() {
        path.with_extension("pdf")
    } else {
        path
    };
    if let Some(v) = vault.filter(|_| path_with_ext.is_relative()) {
        return std::path::Path::new(&v.root).join(path_with_ext);
    }
    path_with_ext
}
