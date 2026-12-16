//! Sorting the entries of the Folders view: the sort order a column click picks, and the comparison.
use std::cmp::Ordering;

use crate::folders_types::{FolderEntry, SortOrder};

use super::labels::{child_count, kind_label};
use super::types::SortColumn;

/// Toggle sort order when a column header is clicked.
pub fn next_sort_for_column(cur: SortOrder, col: SortColumn) -> SortOrder {
    match col {
        SortColumn::Name => match cur {
            SortOrder::NameAsc => SortOrder::NameDesc,
            _ => SortOrder::NameAsc,
        },
        SortColumn::Kind => match cur {
            SortOrder::KindAsc => SortOrder::KindDesc,
            _ => SortOrder::KindAsc,
        },
        SortColumn::Size => match cur {
            SortOrder::SizeDesc => SortOrder::SizeAsc,
            _ => SortOrder::SizeDesc,
        },
        SortColumn::Modified => match cur {
            SortOrder::MtimeDesc => SortOrder::MtimeAsc,
            _ => SortOrder::MtimeDesc,
        },
    }
}

/// Compare two entries using sort order, folders-first flag, and folder child counts.
pub fn compare_with_options(
    a: &FolderEntry,
    b: &FolderEntry,
    sort: SortOrder,
    folders_first: bool,
    all: &[FolderEntry],
) -> Ordering {
    if folders_first && a.is_folder != b.is_folder {
        return if a.is_folder {
            Ordering::Less
        } else {
            Ordering::Greater
        };
    }
    let primary = match sort {
        SortOrder::NameAsc => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
        SortOrder::NameDesc => b.name.to_lowercase().cmp(&a.name.to_lowercase()),
        SortOrder::MtimeDesc => b.mtime_ns.cmp(&a.mtime_ns),
        SortOrder::MtimeAsc => a.mtime_ns.cmp(&b.mtime_ns),
        SortOrder::KindAsc => kind_label(a).cmp(&kind_label(b)),
        SortOrder::KindDesc => kind_label(b).cmp(&kind_label(a)),
        SortOrder::SizeDesc => entry_metric(b, all).cmp(&entry_metric(a, all)),
        SortOrder::SizeAsc => entry_metric(a, all).cmp(&entry_metric(b, all)),
    };
    primary.then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
}

/// The size an entry sorts by: a folder's child count, or a file's bytes.
fn entry_metric(e: &FolderEntry, all: &[FolderEntry]) -> u64 {
    if e.is_folder {
        child_count(all, &e.rel_path) as u64
    } else {
        e.size_bytes
    }
}
