//! Rolls the scored items of one stack or subject up into one group: its value and its least familiar items.

use studyfrog_report::familiarity::{Familiarity, stack_familiarity};

use super::explain::percent;
use super::scored::Scored;
use super::types::{FamGroup, FamRow};

/// How many of the least familiar items each group lists.
const LEAST: usize = 3;

/// Rolls the scored members of one group up into a FamGroup: the group's percent and its least familiar items.
pub(crate) fn group(name: String, members: &[&Scored]) -> FamGroup {
    let scored: Vec<(_, Familiarity)> = members
        .iter()
        .filter_map(|s| s.fam.map(|f| (s.priority, f)))
        .collect();
    let mut rows: Vec<&Scored> = members
        .iter()
        .copied()
        .filter(|s| s.fam.is_some())
        .collect();
    rows.sort_by(|a, b| {
        let (fa, fb) = (
            a.fam.map_or(0.0, |f| f.value),
            b.fam.map_or(0.0, |f| f.value),
        );
        fa.total_cmp(&fb).then(a.uid.cmp(&b.uid))
    });
    let least = rows
        .into_iter()
        .take(LEAST)
        .map(|s| FamRow {
            uid: s.uid,
            title: s.title.clone(),
            percent: percent(s.fam.map_or(0.0, |f| f.value)),
            drivers: s.why.clone(),
        })
        .collect();
    FamGroup {
        name,
        folder: String::new(),
        percent: stack_familiarity(&scored).map(|f| percent(f.value)),
        items: members.len(),
        least,
    }
}
