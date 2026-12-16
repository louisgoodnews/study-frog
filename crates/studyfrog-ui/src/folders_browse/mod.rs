//! Pure browsing, view-mode, sorting, filtering and formatting logic for the Folders view (EPIC-074).

mod labels;
mod listing;
mod nav;
mod sort;
mod types;

pub use labels::{child_count, display_name, kind_label};
pub use listing::{breadcrumbs, visible_dir_entries};
pub use nav::apply_browse;
pub use sort::{compare_with_options, next_sort_for_column};
pub use types::{BrowseMsg, FoldersViewMode, SortColumn};
