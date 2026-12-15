//! The median time per item of each group, the yardstick for a time burden.

use super::*;

/// The median total time per item, for each group, over the items that have any time.
pub(super) fn group_medians(items: &[LeechInput]) -> HashMap<u32, u64> {
    let mut by: HashMap<u32, Vec<u64>> = HashMap::new();
    for i in items.iter().filter(|i| i.total_ms > 0) {
        by.entry(i.group).or_default().push(i.total_ms);
    }
    by.into_iter()
        .map(|(g, mut v)| {
            v.sort_unstable();
            (g, v[(v.len() - 1) / 2])
        })
        .collect()
}
