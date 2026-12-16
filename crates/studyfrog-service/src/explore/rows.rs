//! The rows under a scope: its child stacks, or the items of a stack, each with its performance.

use studyfrog_report::explore::ReviewPoint;
use studyfrog_report::latency::FlipSample;
use studyfrog_store::home::IndexRow;
use studyfrog_store::overview::StackRow;

use crate::explore_types::{Row, RowKind, Scope};

use super::items::{items_in, perf_for};

/// The rows one level down from `scope`: child stacks of the vault or a stack, and the items of a stack.
pub(super) fn rows_for(
    scope: &Scope,
    stacks: &[StackRow],
    index: &[IndexRow],
    data: (&[ReviewPoint], &[FlipSample]),
) -> Vec<Row> {
    let (reviews, samples) = data;
    let mut rows = Vec::new();
    let child_stacks: Vec<&StackRow> = match scope {
        Scope::Vault => stacks.iter().filter(|s| s.parent.is_none()).collect(),
        Scope::Stack(f) => stacks
            .iter()
            .filter(|s| s.parent.as_deref() == Some(f.as_str()))
            .collect(),
        Scope::Item(_) => Vec::new(),
    };
    for s in child_stacks {
        let target = Scope::Stack(s.folder.clone());
        let perf = perf_for(&items_in(&target, index), reviews, samples);
        rows.push(Row {
            label: s.title.clone(),
            kind: RowKind::Stack,
            target,
            perf,
        });
    }
    if let Scope::Stack(f) = scope {
        for i in index
            .iter()
            .filter(|i| i.stack.as_deref() == Some(f.as_str()) || i.also_in.iter().any(|x| x == f))
        {
            let perf = perf_for(&[i], reviews, samples);
            rows.push(Row {
                label: i.title.clone(),
                kind: RowKind::Item(i.kind),
                target: Scope::Item(i.uid),
                perf,
            });
        }
    }
    rows
}
