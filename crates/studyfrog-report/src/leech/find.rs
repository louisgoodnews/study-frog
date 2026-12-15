//! Finding every leech among a set of items, the strongest first.

use super::*;

/// Every item that meets at least one signal, the strongest leech first (ties by item).
pub fn find_leeches(items: &[LeechInput], rules: &LeechRules) -> Vec<LeechItem> {
    let medians = group_medians(items);
    let mut out: Vec<LeechItem> = items
        .iter()
        .filter_map(|i| judge(i, medians.get(&i.group).copied(), rules))
        .collect();
    out.sort_by(|a, b| b.score.total_cmp(&a.score).then(a.item.cmp(&b.item)));
    out
}
