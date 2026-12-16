//! Which items Match mode draws from a scope, and how it orders them by the chosen filter.

use std::cmp::Ordering;

use studyfrog_core::plan::ItemKind;

use crate::library_rows::LibraryItem;

use super::types::MatchFilter;

/// Whether an item is a card or a question inside the stack folder, or anywhere when there is no folder.
pub(crate) fn in_scope(item: &LibraryItem, stack_folder: Option<&str>) -> bool {
    if !matches!(item.row.kind, ItemKind::Card | ItemKind::Question) {
        return false;
    }
    let Some(folder) = stack_folder else {
        return true;
    };
    if folder.is_empty() {
        return true;
    }
    item.row.stacks.iter().any(|s| s == folder)
}

/// Orders two items by the filter: by path, by due day, or by familiarity, with the path as the tie breaker.
pub(crate) fn cmp_items(
    a: &LibraryItem,
    b: &LibraryItem,
    filter: MatchFilter,
    today: i64,
) -> Ordering {
    match filter {
        MatchFilter::All => a.row.path.cmp(&b.row.path),
        MatchFilter::DueFirst => {
            let key = |it: &LibraryItem| match it.row.due_day {
                Some(d) if d <= today => (0u8, d),
                Some(d) => (1u8, d),
                None => (2u8, i64::MAX),
            };
            key(a)
                .cmp(&key(b))
                .then_with(|| a.row.path.cmp(&b.row.path))
        }
        MatchFilter::LeastFamiliar => {
            let fa = a.row.familiarity.unwrap_or(-1.0);
            let fb = b.row.familiarity.unwrap_or(-1.0);
            fa.total_cmp(&fb).then_with(|| a.row.path.cmp(&b.row.path))
        }
    }
}
