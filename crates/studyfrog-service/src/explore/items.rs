//! Which items a scope covers, and the performance of a set of items.

use std::collections::HashSet;

use studyfrog_core::uid::Uid;
use studyfrog_report::explore::{Perf, ReviewPoint, perf_of};
use studyfrog_report::latency::FlipSample;
use studyfrog_store::home::{IndexRow, row_in_stack};

use crate::explore_types::Scope;

/// The indexed items inside a scope: the whole vault, one stack, or one item.
pub(super) fn items_in<'a>(scope: &Scope, index: &'a [IndexRow]) -> Vec<&'a IndexRow> {
    index
        .iter()
        .filter(|i| match scope {
            Scope::Vault => true,
            Scope::Stack(f) => row_in_stack(i, f),
            Scope::Item(u) => i.uid == *u,
        })
        .collect()
}

/// The performance of a set of items, from the reviews and the flip samples that belong to them.
pub(super) fn perf_for(
    items: &[&IndexRow],
    reviews: &[ReviewPoint],
    samples: &[FlipSample],
) -> Perf {
    let uids: HashSet<Uid> = items.iter().map(|i| i.uid).collect();
    let mine: Vec<ReviewPoint> = reviews
        .iter()
        .filter(|r| uids.contains(&r.item))
        .copied()
        .collect();
    perf_of(&mine, samples)
}
