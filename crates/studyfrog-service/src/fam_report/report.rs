//! The familiarity report itself: the spread of values, and the stacks and subjects with their least familiar items.

use studyfrog_core::time::UnixMs;
use studyfrog_core::uid::Uid;
use studyfrog_store::error::StoreError;
use studyfrog_store::overview::load_overview;

use super::explain::percent;
use super::grouping::group;
use super::scored::{Scored, in_scored, score_all};
use super::types::{FamGroup, FamReport};
use crate::fam_refs::average_over;
use crate::subjects::stack_subjects;

/// The report at `now`.
pub fn familiarity_report(
    conn: &rusqlite::Connection,
    now: UnixMs,
) -> Result<FamReport, StoreError> {
    let stacks = load_overview(conn)?.stacks;
    let all = score_all(conn, &stacks, now)?;
    let mut spread = [0_u32; 10];
    let mut by_item: std::collections::BTreeMap<Uid, Vec<f32>> = std::collections::BTreeMap::new();
    for s in &all {
        let values = by_item.entry(s.uid).or_default();
        values.extend(s.fam.map(|f| f.value));
    }
    let averages: Vec<Option<f32>> = by_item
        .values()
        .map(|v| average_over(v.iter().copied()))
        .collect();
    for v in averages.iter().flatten() {
        spread[usize::from((percent(*v) / 10).min(9))] += 1;
    }
    let per_stack = stacks
        .iter()
        .map(|st| FamGroup {
            folder: st.folder.clone(),
            ..group(
                st.title.clone(),
                &all.iter()
                    .filter(|s| in_scored(s, &st.folder))
                    .collect::<Vec<_>>(),
            )
        })
        .collect();
    let mut names: Vec<String> = stacks
        .iter()
        .flat_map(|s| stack_subjects(&stacks, &s.folder))
        .collect();
    names.sort();
    names.dedup();
    let per_subject = names
        .into_iter()
        .map(|n| {
            let members: Vec<&Scored> = all
                .iter()
                .filter(|s| {
                    s.folder
                        .as_deref()
                        .is_some_and(|f| stack_subjects(&stacks, f).contains(&n))
                })
                .collect();
            group(n, &members)
        })
        .collect();
    Ok(FamReport {
        spread,
        unscored: averages.iter().filter(|v| v.is_none()).count(),
        stacks: per_stack,
        subjects: per_subject,
    })
}

/// The familiarity in percent of each item that has a history, averaged over its stacks (STORY-0326: beside the
/// hint counts of the familiarity report).
pub(crate) fn item_percents(
    conn: &rusqlite::Connection,
    now: UnixMs,
) -> Result<std::collections::HashMap<Uid, u8>, StoreError> {
    let stacks = load_overview(conn)?.stacks;
    let all = score_all(conn, &stacks, now)?;
    let mut by_item: std::collections::BTreeMap<Uid, Vec<f32>> = std::collections::BTreeMap::new();
    for s in &all {
        by_item
            .entry(s.uid)
            .or_default()
            .extend(s.fam.map(|f| f.value));
    }
    Ok(by_item
        .into_iter()
        .filter_map(|(uid, v)| average_over(v.iter().copied()).map(|a| (uid, percent(a))))
        .collect())
}
