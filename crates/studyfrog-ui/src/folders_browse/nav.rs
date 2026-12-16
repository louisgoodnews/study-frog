//! Navigating the Folders view: applying a browse message to the view's state.
use crate::folders_types::FoldersState;

use super::sort::next_sort_for_column;
use super::types::BrowseMsg;

/// Apply a browse/navigation message to `FoldersState`.
pub fn apply_browse(f: &mut FoldersState, msg: BrowseMsg) {
    match msg {
        BrowseMsg::SetViewMode(mode) => f.view_mode = mode,
        BrowseMsg::OpenDir(dir) => {
            if f.current_dir != dir {
                f.nav_back.push(std::mem::take(&mut f.current_dir));
                f.nav_forward.clear();
                f.current_dir = dir;
                f.selected = None;
                f.show_starred_only = false;
            }
        }
        BrowseMsg::NavBack => {
            if let Some(prev) = f.nav_back.pop() {
                f.nav_forward.push(std::mem::take(&mut f.current_dir));
                f.current_dir = prev;
                f.selected = None;
                f.show_starred_only = false;
            }
        }
        BrowseMsg::NavForward => {
            if let Some(next) = f.nav_forward.pop() {
                f.nav_back.push(std::mem::take(&mut f.current_dir));
                f.current_dir = next;
                f.selected = None;
                f.show_starred_only = false;
            }
        }
        BrowseMsg::NavUp => {
            if !f.current_dir.is_empty() {
                let parent = f
                    .current_dir
                    .rsplit_once('/')
                    .map_or(String::new(), |(p, _)| p.to_owned());
                f.nav_back.push(std::mem::take(&mut f.current_dir));
                f.nav_forward.clear();
                f.current_dir = parent;
                f.selected = None;
                f.show_starred_only = false;
            }
        }
        BrowseMsg::SetFilter(q) => f.filter = q,
        BrowseMsg::ToggleFoldersFirst => f.folders_mixed = !f.folders_mixed,
        BrowseMsg::ToggleStar(path) => {
            if !f.starred.remove(&path) {
                f.starred.insert(path);
            }
        }
        BrowseMsg::ToggleStarredOnly => f.show_starred_only = !f.show_starred_only,
        BrowseMsg::ToggleSortColumn(col) => f.sort = next_sort_for_column(f.sort, col),
    }
}
