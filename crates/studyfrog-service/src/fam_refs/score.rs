//! Scoring each (item, stack) pair at a time: the familiarity from its history, and its schedule there.

use studyfrog_core::status::{Status, effective_status, status_from_name};
use studyfrog_core::time::UnixMs;
use studyfrog_core::uid::Uid;
use studyfrog_report::familiarity::{fam_params_default, familiarity};
use studyfrog_store::error::StoreError;
use studyfrog_store::item_meta::load_item_meta;
use studyfrog_store::overview::{StackRow, load_indexed_items, load_overview};
use studyfrog_store::reviews_by_stack::load_all_reviews_by_stack;
use studyfrog_store::reviews_hinted::load_hinted_by_stack;
use studyfrog_store::schedule_stacks::load_stack_schedules;
use studyfrog_store::stack_scope::stack_homes;
use studyfrog_store::views::load_all_views;

use crate::fam_all::fam_context;
use crate::library_rows::{events_of, exams};
use crate::settings::scheduler_for;

use super::types::RefScore;

/// Milliseconds in a day.
const DAY_MS: i64 = 86_400_000;

/// The folder of the stack with this id, `None` for the Inbox or an unknown stack.
fn folder_of(stacks: &[StackRow], uid: Uid) -> Option<String> {
    stacks
        .iter()
        .find(|s| s.uid == uid)
        .map(|s| s.folder.clone())
}

/// The score of every (item, stack) at `now`, items in path order and each item's primary stack first.
pub fn reference_scores(
    conn: &rusqlite::Connection,
    now: UnixMs,
) -> Result<Vec<RefScore>, StoreError> {
    let stacks = load_overview(conn)?.stacks;
    let by_folder = exams(conn, &stacks, now.0.div_euclid(DAY_MS))?;
    let (reviews, hints, views) = (
        load_all_reviews_by_stack(conn)?,
        load_hinted_by_stack(conn)?,
        load_all_views(conn)?,
    );
    let meta = load_item_meta(conn)?;
    let homes = stack_homes(conn)?;
    let vault = studyfrog_core::settings::vault_settings_default();
    let sched = load_stack_schedules(conn, |s| scheduler_for(&vault, homes.get(&s)))?;
    let params = fam_params_default();
    let mut out = Vec::new();
    for item in load_indexed_items(conn)? {
        let Some(m) = meta.get(&item.uid) else {
            continue;
        };
        let status: Status = effective_status(
            m.status.as_deref().and_then(status_from_name),
            m.reviews > 0,
        );
        let holders =
            std::iter::once((item.stack, true)).chain(item.also_in.iter().map(|s| (*s, false)));
        for (stack, primary) in holders {
            let folder = folder_of(&stacks, stack);
            let exam = folder
                .as_ref()
                .and_then(|f| by_folder.get(f))
                .map(|d| UnixMs(d * DAY_MS));
            let own = reviews.get(&(item.uid, stack));
            let events = events_of(own, hints.get(&(item.uid, stack)), views.get(&item.uid));
            let ctx = fam_context(&item, status, exam);
            let kept = sched.get(&(item.uid, stack));
            out.push(RefScore {
                uid: item.uid,
                stack,
                folder,
                primary,
                fam: familiarity(&events, now, &ctx, &params),
                events,
                ctx,
                difficulty: kept.and_then(|s| s.memory).map(|m| m.difficulty),
                stability: kept.and_then(|s| s.memory).map(|m| m.stability),
                due: kept.map(|s| s.due),
                reviews: own.map_or(0, |r| r.len() as u32),
            });
        }
    }
    Ok(out)
}
