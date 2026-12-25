//! The entries and breadcrumbs the Folders view lists for the folder it shows.
use crate::folders_types::{FolderEntry, FoldersState};
use crate::view::help::tr;

use super::sort::compare_with_options;

/// Visible entries for the active directory (or starred filter), sorted and filtered.
pub fn visible_dir_entries<'a>(
    entries: &'a [FolderEntry],
    folders: &FoldersState,
) -> Vec<&'a FolderEntry> {
    let q = folders.filter.trim().to_lowercase();
    let mut list: Vec<&FolderEntry> = entries
        .iter()
        .filter(|e| {
            let in_scope = if folders.show_starred_only {
                folders.starred.contains(&e.rel_path)
            } else {
                e.parent == folders.current_dir
            };
            in_scope && (q.is_empty() || e.name.to_lowercase().contains(&q))
        })
        .collect();
    list.sort_by(|a, b| compare_with_options(a, b, folders.sort, !folders.folders_mixed, entries));
    list
}

/// Breadcrumb segments `(label, rel_path)` from vault root to `current_dir`.
pub fn breadcrumbs(current_dir: &str) -> Vec<(String, String)> {
    let mut out = vec![(tr("wizard-step-vault"), String::new())];
    if current_dir.is_empty() {
        return out;
    }
    let mut acc = String::new();
    for part in current_dir.split('/') {
        if !acc.is_empty() {
            acc.push('/');
        }
        acc.push_str(part);
        out.push((part.to_owned(), acc.clone()));
    }
    out
}
