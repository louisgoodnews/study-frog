//! Performance by subject: each subject's items and how they did, from the stacks the items are in.

use std::collections::HashMap;

use studyfrog_report::explore::{Perf, ReviewPoint};
use studyfrog_report::latency::FlipSample;
use studyfrog_store::home::IndexRow;
use studyfrog_store::overview::StackRow;

use crate::subjects::stack_subjects;

use super::items::perf_for;

/// The performance of each subject, sorted by name, over the items of the stacks it covers.
pub(super) fn subject_perfs(
    stacks: &[StackRow],
    index: &[IndexRow],
    data: (&[ReviewPoint], &[FlipSample]),
) -> Vec<(String, Perf)> {
    let mut by_subject: HashMap<String, Vec<&IndexRow>> = HashMap::new();
    for i in index {
        let names = i
            .stack
            .as_deref()
            .map_or_else(Vec::new, |f| stack_subjects(stacks, f));
        for n in names {
            by_subject.entry(n).or_default().push(i);
        }
    }
    let mut out: Vec<(String, Perf)> = by_subject
        .into_iter()
        .map(|(n, items)| (n, perf_for(&items, data.0, data.1)))
        .collect();
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out
}
